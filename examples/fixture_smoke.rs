//! Diagnostic only: no database or GUI framework comparison.
use std::{hint::black_box, sync::atomic::AtomicBool, time::Instant};
fn main() {
    let mut samples = Vec::new();
    let mut checksum = 0;
    for _ in 0..7 {
        let start = Instant::now();
        let result = plybridge_lab::simulate(
            black_box(plybridge_lab::ROWS),
            &AtomicBool::new(false),
            |n| {
                black_box(n);
            },
        );
        assert_eq!(result.checksum, 500_000_500_000);
        assert_eq!(result.processed, plybridge_lab::ROWS);
        assert!(!result.cancelled);
        checksum = result.checksum;
        samples.push(start.elapsed().as_nanos());
    }
    println!(
        "{{\"schema\":1,\"kind\":\"synthetic-fixture-diagnostic\",\"rows\":{},\"checksum\":{},\"samples_ns\":{:?}}}",
        plybridge_lab::ROWS,
        checksum,
        samples
    );
}
