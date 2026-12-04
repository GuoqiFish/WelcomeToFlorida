//! Choose when one write-watch query costs less than two. Adapted from
//! Darner's askcost.rs and 58a9c07a under the component's GPL license.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

const MIN_SAMPLES: u64 = 256;
const REFIT_INTERVAL: u64 = 64;
const DECAY: f64 = 1.0 - 1.0 / 2048.0;

#[derive(Clone, Copy, Debug)]
struct Cost {
    call: f64,
    walked_page: f64,
    dirty_page: f64,
    density: f64,
}

impl Cost {
    fn gap(self, limit: usize) -> usize {
        let per_page = self.walked_page + self.dirty_page * self.density;
        if per_page <= 0.0 {
            limit
        } else {
            ((self.call / per_page) as usize).min(limit)
        }
    }
}

struct Model {
    matrix: [[f64; 3]; 3],
    times: [f64; 3],
    samples: u64,
}

impl Model {
    const fn new() -> Self {
        Self { matrix: [[0.0; 3]; 3], times: [0.0; 3], samples: 0 }
    }

    /// Fit elapsed nanoseconds to a fixed call cost and costs per page walked
    /// and reset. Older calls have less influence after a scene change.
    fn sample(&mut self, pages: usize, dirty: usize, ns: u64) {
        let features = [1.0, pages as f64, dirty as f64];
        for (i, value) in features.into_iter().enumerate() {
            self.times[i] = self.times[i] * DECAY + value * ns as f64;
            for (cell, other) in self.matrix[i].iter_mut().zip(features) {
                *cell = *cell * DECAY + value * other;
            }
        }
        self.samples += 1;
    }

    fn cost(&self) -> Option<Cost> {
        if self.samples < MIN_SAMPLES {
            return None;
        }
        let [[n, pages, dirty], _, _] = self.matrix;
        let density = dirty / pages.max(1.0);
        let det = determinant(self.matrix);
        let scale = n * self.matrix[1][1] * self.matrix[2][2];
        let call_bounds = 1_000.0..=2_000_000.0;
        let fallback = Cost {
            call: (self.times[0] / n).clamp(*call_bounds.start(), *call_bounds.end()),
            walked_page: 100.0,
            dirty_page: 1_400.0,
            density,
        };
        if !det.is_finite() || det.abs() <= scale * 1e-9 {
            return Some(fallback);
        }
        let solve = |column: usize| {
            let mut matrix = self.matrix;
            for (row, time) in matrix.iter_mut().zip(self.times) {
                row[column] = time;
            }
            determinant(matrix) / det
        };
        let [call, walked_page, dirty_page] = [solve(0), solve(1), solve(2)];
        if !(call.is_finite() && walked_page.is_finite() && dirty_page.is_finite()) {
            return Some(fallback);
        }
        Some(Cost {
            call: call.clamp(*call_bounds.start(), *call_bounds.end()),
            walked_page: walked_page.clamp(0.0, 50_000.0),
            dirty_page: dirty_page.clamp(0.0, 50_000.0),
            density,
        })
    }
}

fn determinant([[a, b, c], [d, e, f], [g, h, i]]: [[f64; 3]; 3]) -> f64 {
    a * (e * i - f * h) - b * (d * i - f * g) + c * (d * h - e * g)
}

static MODEL: Mutex<Model> = Mutex::new(Model::new());
static GAP: AtomicUsize = AtomicUsize::new(usize::MAX);

pub(super) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var_os("VICTORY_ASK_JOIN_COST").is_some_and(|value| value == "1"))
}

pub(super) fn sample(pages: usize, dirty: usize, ns: u64, limit: usize) {
    let mut model = MODEL.lock().unwrap_or_else(|e| e.into_inner());
    model.sample(pages, dirty, ns);
    if model.samples.is_multiple_of(REFIT_INTERVAL)
        && let Some(cost) = model.cost()
    {
        GAP.store(cost.gap(limit), Relaxed);
    }
}

pub(super) fn gap(initial: usize) -> usize {
    match GAP.load(Relaxed) {
        usize::MAX => initial,
        current => current,
    }
}

pub(super) fn log(initial: usize, page_bytes: usize) {
    static NEXT_LOG: AtomicU64 = AtomicU64::new(0);
    let now = crate::host::now_ms();
    if now >= NEXT_LOG.load(Relaxed) {
        NEXT_LOG.store(now + 5000, Relaxed);
        let model = MODEL.lock().unwrap_or_else(|e| e.into_inner());
        tracing::info!(gap_kib = gap(initial) * (page_bytes / 1024), samples = model.samples, "adaptive write-watch join gap");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn separates_fixed_call_cost_from_walk_and_reset_costs() {
        let mut model = Model::new();
        assert!(model.cost().is_none());
        for i in 0..4000 {
            let pages = 1 + (i * 37) % 300;
            let dirty = (i * 13) % 50;
            model.sample(pages, dirty, 30_000 + 200 * pages as u64 + 1_500 * dirty as u64);
        }
        let cost = model.cost().unwrap();
        assert!((cost.call - 30_000.0).abs() < 50.0, "{cost:?}");
        assert!((cost.walked_page - 200.0).abs() < 1.0, "{cost:?}");
        assert!((cost.dirty_page - 1_500.0).abs() < 2.0, "{cost:?}");
        assert_eq!(cost.gap(1), 1);
        assert!(Cost { density: 3.0, ..cost }.gap(128) < cost.gap(128));
    }
}
