//! NVMe 健康内联块：把 `nvme0` 的 SMART（已用寿命/温度/备用/告警）直接
//! 画进对应 `ndaX` 磁盘卡片，避免用户再跳“设备页 → NVMe 页”找数据。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{DeviceInfo, HardwareModel, NvmeDevice};

/// 磁盘名尾部的数字（`nda0` → `0`），用于关联 `nvme0` 控制器。
fn trailing_number(name: &str) -> &str {
    let body = name.trim_end_matches(|c: char| c.is_ascii_digit());
    &name[body.len()..]
}

/// 按 `nda0` ↔ `nvme0` 的数字后缀找控制器节点（即使 SMART 尚未回填）。
pub fn controller<'a>(model: &'a HardwareModel, disk_name: &str) -> Option<&'a DeviceInfo> {
    // 只有 FreeBSD NVMe 命名空间盘 ndaX 才对应 nvmeX；da0 可能是 USB/SATA。
    if !disk_name.starts_with("nda") {
        return None;
    }
    let num = trailing_number(disk_name);
    if num.is_empty() {
        return None;
    }
    model.devices.iter().find(|device| {
        device
            .name
            .as_deref()
            .is_some_and(|name| name.starts_with("nvme") && trailing_number(name) == num)
    })
}

/// 已回填 SMART 的 NVMe 设备。
pub fn matching<'a>(model: &'a HardwareModel, disk_name: &str) -> Option<&'a NvmeDevice> {
    controller(model, disk_name).and_then(|device| device.nvme.as_ref())
}

/// 在磁盘卡片里追加 NVMe SMART 进度条与关键数字。
pub fn inline_block(card: &gtk::Box, nvme: &NvmeDevice) {
    let used = nvme.smart.percentage_used;
    let bar = gtk::ProgressBar::new();
    bar.set_fraction(f64::from(used) / 100.0);
    bar.set_tooltip_text(Some(&format!(
        "{} {used}%: ≤5% green / ≤20% yellow / >20% red",
        tr("NVMe 已用寿命", "NVMe wear")
    )));
    bar.add_css_class(if used <= 5 {
        "bar-good"
    } else if used <= 20 {
        "bar-warn"
    } else {
        "bar-bad"
    });
    card.append(&bar);

    let health = if nvme.smart.critical_warning.any() {
        tr("告警", "warning")
    } else {
        tr("正常", "normal")
    };
    let status = gtk::Label::new(Some(&format!(
        "{} {used}% · {} {:.1} °C · {} {}% · {}: {health}",
        tr("NVMe 已用寿命", "NVMe wear"),
        tr("温度", "Temperature"),
        nvme.smart.temperature_celsius,
        tr("可用备用", "Available spare"),
        nvme.smart.available_spare,
        tr("健康", "Health")
    )));
    status.set_xalign(0.0);
    status.set_wrap(true);
    status.add_css_class("field-value");
    status.set_tooltip_text(Some(&format!(
        "{} ({}): data read {} / written {}; power-on {} h; media errors {}",
        tr("NVMe SMART", "NVMe SMART"),
        nvme.controller.model,
        nvme.smart.data_units_read,
        nvme.smart.data_units_written,
        nvme.smart.power_on_hours,
        nvme.smart.media_errors
    )));
    card.append(&status);
}
