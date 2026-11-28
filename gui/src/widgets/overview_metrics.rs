//! 概览指标辅助：存储健康 / 温度状态。

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

pub(super) fn storage_metric(model: &HardwareModel) -> (String, &'static str, &'static str) {
    let used = model
        .devices
        .iter()
        .filter_map(|device| device.nvme.as_ref())
        .map(|nvme| nvme.smart.percentage_used)
        .max();
    match used {
        Some(used) => (
            format!("{used}"),
            tr("%（已用寿命）", "% wear"),
            smart_status(used),
        ),
        None => (
            format!("{}", model.storage.len()),
            tr("块磁盘", "disks"),
            "",
        ),
    }
}

pub(super) fn smart_status(used: u8) -> &'static str {
    if used <= 5 {
        "good"
    } else if used <= 20 {
        "warn"
    } else {
        "bad"
    }
}

pub(super) fn temp_status(value: f64) -> &'static str {
    if value < 60.0 {
        "good"
    } else if value < 80.0 {
        "warn"
    } else {
        "bad"
    }
}
