//! Next-fit allocation for a descriptor heap's transient range.

pub(super) struct DynamicSlots {
    next: usize,
    count: usize,
    taken: Vec<u64>,
    retiring: Vec<u64>,
}

impl DynamicSlots {
    pub(super) fn new(count: u32) -> Self {
        let count = count as usize;
        Self {
            next: 0,
            count,
            taken: vec![0; count.div_ceil(64)],
            retiring: vec![0; count.div_ceil(64)],
        }
    }

    #[cfg(feature = "diagnostics")]
    pub(super) fn get(&self, index: u32) -> Option<bool> {
        let index = index as usize;
        (index < self.count).then(|| self.taken[index / 64] & (1 << (index % 64)) != 0)
    }

    /// Search in cursor order. The second search extends past the cursor
    /// so it can find a run that starts before it, without wrapping a table
    /// across the physical end of the heap.
    pub(super) fn take(&mut self, n: u32) -> Option<u32> {
        let n = n as usize;
        debug_assert!(n > 0);
        let first = self
            .find_run(self.next, self.count, n)
            .or_else(|| self.find_run(0, (self.next + n - 1).min(self.count), n))?;
        let end = first + n;
        self.change(first, end, true, |_, _| {});
        self.next = end % self.count;
        Some(first as u32)
    }

    /// Report only slots that were actually held, as callers may return
    /// part of a range or return the same range twice. Each mask is relative
    /// to the first slot in its word.
    pub(super) fn release(
        &mut self,
        first: u32,
        n: u32,
        released_in_word: impl FnMut(u32, u64),
    ) -> Option<u32> {
        let first = first as usize;
        if first > self.count {
            return None;
        }
        let end = first.saturating_add(n as usize).min(self.count);
        Some(self.change(first, end, false, released_in_word))
    }

    /// Claim slots for reference removal without making them allocatable.
    /// Another return of overlapping slots can only claim the remainder.
    pub(super) fn begin_release(&mut self, ranges: impl Iterator<Item = (u32, u32)>) -> Vec<(usize, u64)> {
        let mut claimed = Vec::new();
        for (first, n) in ranges {
            let first = first as usize;
            let end = first.saturating_add(n as usize).min(self.count);
            for (word, mask) in range_words(first, end) {
                let pending = self.taken[word] & mask & !self.retiring[word];
                if pending != 0 {
                    self.retiring[word] |= pending;
                    claimed.push((word, pending));
                }
            }
        }
        claimed
    }

    /// Publish slots only after the caller has detached all old references.
    pub(super) fn finish_release(&mut self, claimed: Vec<(usize, u64)>) -> u32 {
        let mut count = 0;
        for (word, mask) in claimed {
            debug_assert_eq!(self.retiring[word] & mask, mask);
            self.retiring[word] &= !mask;
            self.taken[word] &= !mask;
            count += mask.count_ones();
        }
        count
    }

    pub(super) fn retiring_slots(&self) -> u32 {
        self.retiring.iter().map(|word| word.count_ones()).sum()
    }

    fn find_run(&self, start: usize, end: usize, n: usize) -> Option<usize> {
        let last = end.checked_sub(n)?;
        let mut first = self.next_slot(start, end, false);
        while first <= last {
            let stop = first + n;
            let blocked = self.next_slot(first, stop, true);
            if blocked == stop {
                return Some(first);
            }
            first = self.next_slot(blocked + 1, end, false);
        }
        None
    }

    /// Find a slot of the requested state before end, or return end.
    fn next_slot(&self, mut start: usize, end: usize, taken: bool) -> usize {
        while start < end {
            let word = self.taken[start / 64];
            let matching = (if taken { word } else { !word }) & (u64::MAX << (start % 64));
            if matching != 0 {
                return ((start & !63) + matching.trailing_zeros() as usize).min(end);
            }
            start = (start | 63) + 1;
        }
        end
    }

    fn change(
        &mut self,
        first: usize,
        end: usize,
        take: bool,
        mut released_in_word: impl FnMut(u32, u64),
    ) -> u32 {
        let mut released = 0;
        for (index, mask) in range_words(first, end) {
            let word = &mut self.taken[index];
            if take {
                *word |= mask;
            } else {
                let returned = *word & mask & !self.retiring[index];
                *word &= !returned;
                released += returned.count_ones();
                if returned != 0 {
                    released_in_word((index * 64) as u32, returned);
                }
            }
        }
        released
    }
}

fn range_words(mut first: usize, end: usize) -> impl Iterator<Item = (usize, u64)> {
    std::iter::from_fn(move || {
        if first >= end {
            return None;
        }
        let base = first & !63;
        let limit = (base + 64).min(end);
        let mask = (u64::MAX << (first - base)) & (u64::MAX >> (64 - (limit - base)));
        first = limit;
        Some((base / 64, mask))
    })
}

#[cfg(test)]
mod tests {
    use super::DynamicSlots;

    #[test]
    fn a_table_in_retirement_is_unavailable_until_references_are_detached() {
        let mut slots = DynamicSlots::new(66);
        assert_eq!(slots.take(66), Some(0));
        let interior = slots.begin_release([(1, 64)].into_iter());
        assert!(slots.begin_release([(2, 63)].into_iter()).is_empty());
        assert_eq!(slots.release(1, 64, |_, _| unreachable!()), Some(0));
        assert_eq!(slots.take(1), None);

        // A different return can finish while the first batch is outside the lock.
        let ends = slots.begin_release([(0, 66)].into_iter());
        assert_eq!(slots.finish_release(ends), 2);
        assert_eq!(slots.take(1), Some(0));
        assert_eq!(slots.take(1), Some(65));
        assert_eq!(slots.take(1), None);

        assert_eq!(slots.finish_release(interior), 64);
        assert_eq!(slots.take(64), Some(1));
    }

    #[test]
    fn allocation_order_and_returns_match_the_slot_scan() {
        let mut random = 0x9fe77ad315d38b59u64;
        let mut next = || {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            random as usize
        };
        for count in [1, 32, 63, 64, 65, 129, 511, 262_144] {
            let mut slots = DynamicSlots::new(count);
            let count = count as usize;
            let mut taken = vec![false; count];
            let mut cursor = 0;
            for i in 0..4000 {
                if i % 3 != 0 {
                    let n = 1 + next() % count.min(193);
                    let second_end = (cursor + n - 1).min(count);
                    let expected = (cursor..count)
                        .find(|&start| {
                            start + n <= count && !taken[start..start + n].contains(&true)
                        })
                        .or_else(|| {
                            (0..second_end).find(|&start| {
                                start + n <= second_end && !taken[start..start + n].contains(&true)
                            })
                        });
                    assert_eq!(slots.take(n as u32), expected.map(|i| i as u32));
                    if let Some(start) = expected {
                        taken[start..start + n].fill(true);
                        cursor = (start + n) % count;
                    }
                } else {
                    let first = next() % count;
                    let n = 1 + next() % count.min(233);
                    let range = first..(first + n).min(count);
                    let expected: Vec<_> = range.clone().filter(|&index| taken[index]).collect();
                    let mut returned = Vec::new();
                    assert_eq!(
                        slots.release(first as u32, n as u32, |base, mut mask| {
                            while mask != 0 {
                                returned.push((base + mask.trailing_zeros()) as usize);
                                mask &= mask - 1;
                            }
                        }),
                        Some(expected.len() as u32)
                    );
                    assert_eq!(returned, expected);
                    taken[range].fill(false);
                }
                assert_eq!(slots.next, cursor);
            }
        }
    }
}
