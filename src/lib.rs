//! Synthetic GUI fixture, not a production chess record model.
pub mod job;
pub mod lab;
pub mod paging;
pub mod preview;
pub mod table;
use std::sync::atomic::{AtomicBool, Ordering};
pub const ROWS: usize = 1_000_000;
pub const MAX_PAGE: usize = 4096;
pub fn row(index: usize) -> Option<String> {
    (index < ROWS).then(|| format!("Synthetic game {}", index + 1))
}
pub fn page(start: usize, limit: usize, reverse: bool) -> Vec<String> {
    let end = start.saturating_add(limit.min(MAX_PAGE)).min(ROWS);
    (start.min(ROWS)..end)
        .filter_map(|i| row(if reverse { ROWS - 1 - i } else { i }))
        .collect()
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkResult {
    pub processed: usize,
    pub checksum: u64,
    pub cancelled: bool,
}
/// Deliberately synthetic bounded work with deterministic checksum and cancellation.
pub fn simulate<F: FnMut(usize)>(count: usize, stop: &AtomicBool, mut progress: F) -> WorkResult {
    let count = count.min(ROWS);
    let mut result = WorkResult {
        processed: 0,
        checksum: 0,
        cancelled: false,
    };
    progress(0);
    while result.processed < count {
        if stop.load(Ordering::Relaxed) {
            result.cancelled = true;
            return result;
        }
        let end = (result.processed + 1024).min(count);
        for i in result.processed..end {
            result.checksum += i as u64 + 1;
        }
        result.processed = end;
        progress(end);
    }
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lazy_bounds() {
        assert_eq!(row(0).as_deref(), Some("Synthetic game 1"));
        assert_eq!(row(ROWS - 1).as_deref(), Some("Synthetic game 1000000"));
        assert_eq!(row(ROWS), None);
        assert_eq!(page(ROWS - 2, 100, false).len(), 2);
        assert_eq!(page(0, 1, true), ["Synthetic game 1000000"]);
        assert!(page(usize::MAX, usize::MAX, false).is_empty());
        assert_eq!(page(0, usize::MAX, false).len(), MAX_PAGE);
    }
    #[test]
    fn deterministic_work_and_progress() {
        let stop = AtomicBool::new(false);
        let mut progress = Vec::new();
        let result = simulate(ROWS, &stop, |n| progress.push(n));
        assert_eq!(result.processed, ROWS);
        assert_eq!(result.checksum, 500_000_500_000);
        assert!(!result.cancelled);
        assert_eq!(progress.first(), Some(&0));
        assert_eq!(progress.last(), Some(&ROWS));
        assert!(progress.windows(2).all(|p| p[0] < p[1]));
    }
    #[test]
    fn cancellation_is_bounded() {
        let stop = AtomicBool::new(false);
        let result = simulate(ROWS, &stop, |n| {
            if n >= 1024 {
                stop.store(true, Ordering::Relaxed);
            }
        });
        assert!(result.cancelled);
        assert_eq!(result.processed, 1024);
        assert_eq!(result.checksum, 524800);
    }
}
