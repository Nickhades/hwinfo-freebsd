//! M9：逐核负载 C→Rust 管道（首次无效、第二次有效、不伪造 0%）。

use std::time::Duration;

#[test]
fn cpu_load_first_invalid_then_valid() {
    let first = core_rs::collector::cpu_load::collect().expect("first cp_times");
    assert!(first.cpu_count > 0, "no CPU cores");
    assert!(
        first.cores.iter().all(|core| core.load_percent.is_none()),
        "first sample must be invalid: {:?}",
        first.cores
    );
    std::thread::sleep(Duration::from_millis(1100));
    let second = core_rs::collector::cpu_load::collect().expect("second cp_times");
    assert_eq!(second.cpu_count, first.cpu_count);
    assert!(
        second.cores.iter().any(|core| core.load_percent.is_some()),
        "second sample must have valid loads: {:?}",
        second.cores
    );
    for core in &second.cores {
        if let Some(load) = core.load_percent {
            assert!((0.0..=100.0).contains(&load), "load out of range: {load}");
        }
    }
}
