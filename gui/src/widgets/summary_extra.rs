//! 摘要页 USB / 传感器 / 健康卡片。

use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::summary_cards::{card, field};

pub(super) fn usb_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("USB", "USB"));
    if model.usb_devices.is_empty() {
        field(
            &grid,
            0,
            tr("状态", "Status"),
            tr("未检测到（可能需要 root）", "none (root may be required)"),
        );
        return frame;
    }
    for (index, usb) in model.usb_devices.iter().take(6).enumerate() {
        field(
            &grid,
            index as i32,
            &format!("{}", index + 1),
            &format!("{} · {}", usb.display_name(), usb.vendor_product()),
        );
    }
    if model.usb_devices.len() > 6 {
        field(
            &grid,
            6,
            "…",
            &format!("+{} more", model.usb_devices.len() - 6),
        );
    }
    frame
}

pub(super) fn sensor_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("传感器", "Sensors"));
    let temperatures = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == core_rs::model::SensorKind::Temperature)
        .count();
    let fans = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == core_rs::model::SensorKind::Fan)
        .count();
    let max = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == core_rs::model::SensorKind::Temperature)
        .map(|sensor| sensor.value)
        .reduce(f64::max)
        .unwrap_or(0.0);
    field(
        &grid,
        0,
        tr("总数", "Total"),
        &model.sensors.len().to_string(),
    );
    field(
        &grid,
        1,
        tr("温度 / 风扇", "Temp / fans"),
        &format!("{temperatures} / {fans}"),
    );
    field(
        &grid,
        2,
        tr("最高温度", "Max temp"),
        &format!("{max:.1} °C"),
    );
    frame
}

pub(super) fn health_card(model: &HardwareModel) -> gtk::Frame {
    let (frame, grid) = card(tr("健康 / 功耗", "Health / power"));
    if let Some(battery) = &model.battery {
        field(
            &grid,
            0,
            tr("电池健康", "Battery health"),
            &battery
                .health_percent
                .map(|v| format!("{v:.1}%"))
                .unwrap_or_else(|| "-".to_owned()),
        );
        field(
            &grid,
            1,
            tr("循环 / 电量", "Cycles / charge"),
            &format!(
                "{} / {:.1}%",
                battery.cycle_count.unwrap_or(0),
                battery.capacity_percent.unwrap_or(0.0)
            ),
        );
        field(
            &grid,
            2,
            tr("功耗", "Power"),
            &format!("{} mW", battery.rate_mw.unwrap_or(0).abs()),
        );
    } else {
        field(
            &grid,
            0,
            tr("电池", "Battery"),
            tr("未检测到", "not detected"),
        );
    }
    let nvme = model
        .devices
        .iter()
        .filter_map(|device| device.nvme.as_ref())
        .next();
    if let Some(nvme) = nvme {
        field(
            &grid,
            3,
            "NVMe",
            &format!(
                "{}% wear · {:.1} °C",
                nvme.smart.percentage_used, nvme.smart.temperature_celsius
            ),
        );
    }
    frame
}
