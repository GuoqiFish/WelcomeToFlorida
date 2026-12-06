//! Indexed resource passes can finish before a list that will run earlier.
//! Move their work to the next title submission before it reads those resources.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};
use std::{collections::BTreeMap, mem};

use super::{HostList, Step, aside::Refresh};
use crate::texture::PreludeUpload;

struct Passes<T> {
    epoch: u64,
    open: BTreeMap<u64, usize>,
    pending: T,
}

struct Queue<T> {
    state: Mutex<Passes<T>>,
    finished: Condvar,
}

struct Pass<'a, T> {
    queue: &'a Queue<T>,
    epoch: u64,
}

impl<T: Default> Queue<T> {
    const fn new(pending: T) -> Self {
        Self {
            state: Mutex::new(Passes {
                epoch: 0,
                open: BTreeMap::new(),
                pending,
            }),
            finished: Condvar::new(),
        }
    }

    fn begin(&self) -> Pass<'_, T> {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let epoch = state.epoch;
        *state.open.entry(epoch).or_default() += 1;
        Pass { queue: self, epoch }
    }

    fn update(&self, update: impl FnOnce(&mut T)) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        update(&mut state.pending);
    }

    fn wait(&self, timeout: Duration) -> bool {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        let epoch = state.epoch;
        state.epoch += 1;
        // New passes cannot affect lists that are already translated and ready.
        let outstanding = |state: &Passes<T>| {
            state
                .open
                .first_key_value()
                .is_some_and(|(first, _)| *first <= epoch)
        };
        let (state, _) = self
            .finished
            .wait_timeout_while(state, timeout, |state| outstanding(state))
            .unwrap_or_else(|e| e.into_inner());
        !outstanding(&state)
    }

    fn take(&self) -> T {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        mem::take(&mut state.pending)
    }
}

impl<T> Drop for Pass<'_, T> {
    fn drop(&mut self) {
        let mut state = self.queue.state.lock().unwrap_or_else(|e| e.into_inner());
        let count = state.open.get_mut(&self.epoch).unwrap();
        *count -= 1;
        if *count == 0 {
            state.open.remove(&self.epoch);
            self.queue.finished.notify_all();
        }
    }
}

#[derive(Default)]
struct Pending {
    refreshes: Vec<Refresh>,
    uploads: Vec<PreludeUpload>,
}

static QUEUE: Queue<Pending> = Queue::new(Pending {
    refreshes: Vec::new(),
    uploads: Vec::new(),
});
static STATS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

pub(crate) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| {
        let enabled = crate::list::thin::wanted()
            && std::env::var_os("VICTORY_THIN_RESOURCE_ORDER").is_some_and(|value| value == "1");
        if enabled {
            tracing::info!(
                "indexed texture uploads and heap buffer refreshes follow title submissions"
            );
        }
        enabled
    })
}

pub(crate) struct ResourcePass {
    pass: Pass<'static, Pending>,
}

pub(crate) fn begin_pass() -> ResourcePass {
    ResourcePass {
        pass: QUEUE.begin(),
    }
}

impl ResourcePass {
    pub(crate) fn queue_refreshes(self, refreshes: &[Refresh]) {
        if !refreshes.is_empty() {
            self.pass
                .queue
                .update(|pending| pending.refreshes.extend_from_slice(refreshes));
        }
    }
}

pub(crate) fn queue_upload(upload: PreludeUpload) {
    QUEUE.update(|pending| pending.uploads.push(upload));
}

pub(super) fn wait_for_passes() {
    // Some passes may depend on the queue making progress. Their own list
    // retains its updates and any work queued after the limit remains pending.
    const LIMIT: Duration = Duration::from_millis(50);
    let start = Instant::now();
    let complete = QUEUE.wait(LIMIT);
    let wait = start.elapsed().as_micros() as u64;
    STATS[2].fetch_add(wait, Relaxed);
    STATS[3].fetch_max(wait, Relaxed);
    STATS[4].fetch_add(u64::from(!complete), Relaxed);
}

pub(super) fn prepend(list: &HostList) {
    // Claim under the submission lock so the first list to run owns the updates.
    let pending = QUEUE.take();
    STATS[0].fetch_add(pending.uploads.len() as u64, Relaxed);
    STATS[1].fetch_add(pending.refreshes.len() as u64, Relaxed);
    pending.prepend(list);
}

impl Pending {
    fn prepend(self, list: &HostList) {
        if self.refreshes.is_empty() && self.uploads.is_empty() {
            return;
        }
        let refreshes = self.refreshes.into_iter().filter_map(|(shadow, from, to)| {
            (to > from).then(|| Step::Refresh(shadow, from as usize, (to - from) as usize))
        });
        // Include these reads in normal flight and card-copy dependency checks.
        let textures = self
            .uploads
            .iter()
            .map(|upload| Step::Texture(upload.staging()));
        let mut deferred = list.deferred();
        deferred.copies.splice(0..0, refreshes.chain(textures));
        deferred.ordered_uploads.extend(self.uploads);
    }
}

pub(super) fn log() {
    if enabled() {
        let [uploads, refreshes, micros, longest, timeouts] =
            STATS.each_ref().map(|n| n.swap(0, Relaxed));
        tracing::info!(
            uploads,
            refreshes,
            micros,
            longest,
            timeouts,
            "thin resource submission order"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{descriptor::IN_TEXTURE_PASS, list::ensure_state, object, resource, texture};
    use std::sync::mpsc;
    use windows::Win32::Graphics::Direct3D12::*;

    #[test]
    fn submission_claims_updates_from_passes_on_other_threads() {
        let queue = Queue::new(Vec::new());
        std::thread::scope(|scope| {
            let (opened, ready) = mpsc::channel();
            let (closed, close) = mpsc::channel();
            let worker = &queue;
            scope.spawn(move || {
                let _pass = worker.begin();
                opened.send(()).unwrap();
                close.recv().unwrap();
                worker.update(|pending| pending.push(42));
            });
            ready.recv().unwrap();
            assert!(!queue.wait(Duration::ZERO));
            assert!(queue.take().is_empty());
            closed.send(()).unwrap();
            assert!(queue.wait(Duration::from_secs(2)));
            assert_eq!(queue.take(), vec![42]);
            assert!(queue.take().is_empty());
        });
    }

    #[test]
    #[ignore = "run separately with VICTORY_THIN=1, toggling VICTORY_THIN_RESOURCE_ORDER"]
    fn indexed_buffer_reaches_the_first_gpu_reader() {
        let host = super::super::host().expect("D3D12 test device");
        assert!(crate::list::thin::wanted());
        let mut title = vec![0u8; 4096];
        let start = title.as_mut_ptr() as u64;
        let len = title.len() as u64;
        crate::shadow::register(start as usize, start, len);
        let shadow = crate::shadow::find(start, len).unwrap();

        let initial = host.new_list().unwrap();
        shadow.refresh(&initial, start, len);
        initial.close();
        host.execute_sync_internal(&initial);
        title.fill(0x5a);

        let producer = host.new_list().unwrap();
        shadow.refresh(&producer, start, len);
        if enabled() {
            begin_pass().queue_refreshes(&[(shadow.clone(), start, start + len)]);
        }
        producer.close();

        let read = |expected| {
            let output = host.read_back_buffer(len).unwrap();
            let reader = host.new_list().unwrap();
            // SAFETY: the copy uses live buffers and covers their registered range.
            unsafe {
                reader
                    .list
                    .CopyBufferRegion(&output, 0, &shadow.buffer, 0, len)
            };
            reader.close();
            let _ = host.submit(&[&reader], &[], false, true);
            // SAFETY: the submission has completed and the buffer contains the copy.
            unsafe {
                let mut data = std::ptr::null_mut();
                output.Map(0, None, Some(&mut data)).unwrap();
                assert!(
                    std::slice::from_raw_parts(data.cast::<u8>(), len as usize)
                        .iter()
                        .all(|&byte| byte == expected)
                );
                output.Unmap(0, None);
            }
        };
        read(if enabled() { 0x5a } else { 0 });
        let _ = host.submit(&[&producer], &[], false, true);
        read(0x5a);
        crate::shadow::unregister(start as usize, start);
    }

    #[test]
    #[ignore = "run separately with VICTORY_THIN=1 and VICTORY_PRELUDE_UPLOADS=1"]
    fn indexed_texture_reaches_the_first_gpu_reader() {
        let host = super::super::host().expect("D3D12 test device");
        assert!(crate::list::thin::wanted() && texture::prelude_uploads());
        let adapter = host.adapter.as_ref().unwrap();
        // SAFETY: a query of the test device's adapter.
        let adapter = unsafe { adapter.GetDesc1() }.unwrap();
        let end = adapter
            .Description
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(adapter.Description.len());
        println!(
            "{} (vendor {:#06x}, order={})",
            String::from_utf16_lossy(&adapter.Description[..end]),
            adapter.VendorId,
            enabled()
        );

        let title = resource::test_title_texture();
        let (memory, desc) = resource::texture_memory(title).unwrap();
        let title_bytes = resource::texture_layout(&desc).unwrap().size as usize;
        let copy = resource::host_copy(title).unwrap();
        let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
        let mut bytes = 0;
        // SAFETY: this resource has one subresource and both outputs fit.
        unsafe {
            host.device.GetCopyableFootprints(
                &copy.texture.GetDesc(),
                0,
                1,
                0,
                Some(&mut footprint),
                None,
                None,
                Some(&mut bytes),
            );
        }
        let texels = || D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: each location only borrows a resource kept through execution.
            pResource: unsafe { std::mem::transmute_copy(&copy.texture) },
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: 0,
            },
        };
        let buffer = |resource: &ID3D12Resource| D3D12_TEXTURE_COPY_LOCATION {
            // SAFETY: as with the texture location, the resource is only borrowed.
            pResource: unsafe { std::mem::transmute_copy(resource) },
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: footprint,
            },
        };

        let gpu_write = |value, publish| {
            let (upload, data) = host.upload_buffer(bytes).unwrap();
            let writer = host.new_list().unwrap();
            ensure_state(&writer, title, D3D12_RESOURCE_STATE_COPY_DEST.0 as u32);
            // SAFETY: upload memory is mapped and the copy fits both resources.
            unsafe {
                std::ptr::write_bytes(data, value, bytes as usize);
                writer
                    .list
                    .CopyTextureRegion(&texels(), 0, 0, 0, &buffer(&upload), None);
            }
            if publish {
                writer.note_texture_write(title, &copy.texture);
            }
            writer.close();
            host.execute_sync_internal(&writer);
        };
        let record_upload = || {
            let _pass = begin_pass();
            let producer = host.new_list().unwrap();
            IN_TEXTURE_PASS.set(true);
            texture::PICKING.set(Some(u64::MAX));
            texture::upload_from(&producer, title, 0);
            texture::PICKING.set(None);
            IN_TEXTURE_PASS.set(false);
            assert_eq!(producer.deferred().prelude_uploads.len(), 1);
            producer.close();
            producer
        };
        let read = |expected| {
            let out = host.read_back_buffer(bytes).unwrap();
            let reader = host.new_list().unwrap();
            ensure_state(&reader, title, D3D12_RESOURCE_STATE_COPY_SOURCE.0 as u32);
            // SAFETY: the reader is open and both copy locations fit their resources.
            unsafe {
                reader
                    .list
                    .CopyTextureRegion(&buffer(&out), 0, 0, 0, &texels(), None)
            };
            reader.close();
            let _ = host.submit(&[&reader], &[], false, true);
            // SAFETY: the GPU submission has completed and the buffer holds the footprint.
            unsafe {
                let mut at = std::ptr::null_mut();
                out.Map(0, None, Some(&mut at)).unwrap();
                for row in 0..4 {
                    let offset =
                        footprint.Offset as usize + row * footprint.Footprint.RowPitch as usize;
                    assert_eq!(
                        std::slice::from_raw_parts(at.cast::<u8>().add(offset), 16),
                        &[expected; 16]
                    );
                }
                out.Unmap(0, None);
            }
        };
        let title_write = |value| {
            // SAFETY: the test owns the title allocation and no recording thread reads it.
            unsafe { std::ptr::write_bytes(memory.cast_mut(), value, title_bytes) };
        };

        gpu_write(0, false);
        let producer = record_upload();
        title_write(0x5a);
        read(if enabled() { 0x5a } else { 0 });
        let _ = host.submit(&[&producer], &[], false, true);
        read(0x5a);
        drop(producer);
        texture::unstage(title);

        title_write(0x72);
        let producer = record_upload();
        gpu_write(0xa5, true);
        read(0xa5);
        let _ = host.submit(&[&producer], &[], false, true);
        read(0xa5);
        drop(producer);
        let release = object::slot::<extern "system" fn(object::This) -> u32>(title, 0x10);
        release(title);
    }
}
