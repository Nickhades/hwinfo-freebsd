//! 系统概览页：仪表盘大数值卡 + SMBIOS 摘要 + 健康提示。
//!
//! 只负责渲染；数值随模型重建，温度卡由主窗口 1s 定时器实时更新。

use gtk::prelude::*;
use gtk4 as gtk;

use std::collections::HashSet;

use core_rs::i18n::tr;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

use super::battery_card;
use super::detail_common::{clear, format_bytes, opt, section, title, warn};
use super::distribution;
use super::gpu_card;
use super::metric_card::MetricCard;
use super::pinned_card::PinnedCard;
use super::system_info_card;

/// 概览页句柄：温度卡需要在定时器中实时刷新。
pub struct OverviewPage {
    pub temp: Option<MetricCard>,
    pub pinned: PinnedCard,
}

pub fn build(
    container: &gtk::Box,
    model: &HardwareModel,
    pinned: &HashSet<String>,
) -> OverviewPage {
    clear(container);
    container.append(&title(tr("系统概览", "System overview")));

    let subtitle = gtk::Label::new(Some(&format!(
        "{} {} · {} {} · {} {}",
        opt(&model
            .smbios
            .as_ref()
            .and_then(|s| s.system.manufacturer.clone())),
        opt(&model.smbios.as_ref().and_then(|s| s.system.product.clone())),
        model.len(),
        tr("设备", "devices"),
        model.sensors.len(),
        tr("传感器", "sensors"),
    )));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    container.append(&subtitle);

    if let Some(note) = model.smbios.as_ref().and_then(|smbios| smbios.note.clone()) {
        warn(container, &note);
    }

    let grid = gtk::Grid::builder()
        .column_spacing(10)
        .row_spacing(10)
        .column_homogeneous(true)
        .build();
    grid.set_margin_top(8);

    // CPU 温度：取所有温度读数的最大值；定时器会持续更新。
    let temp = max_temperature(model);
    let temp_card = MetricCard::new(tr("CPU 温度", "CPU temperature"), "°C");
    if let Some(value) = temp {
        temp_card.set_value(&format!("{value:.1}"));
        temp_card.set_status(temp_status(value));
    }
    grid.attach(&temp_card.widget(), 0, 0, 1, 1);

    // 内存：SMBIOS Type 17 已安装容量；缺失时显示 —。
    let installed_memory = memory_bytes(model);
    let memory_card = MetricCard::new(
        tr("已安装内存", "Installed memory"),
        if installed_memory == 0 {
            tr("需 root", "root required")
        } else {
            ""
        },
    );
    let memory_text = if installed_memory == 0 {
        "—".to_owned()
    } else {
        format_bytes(installed_memory)
    };
    memory_card.set_value(&memory_text);
    grid.attach(&memory_card.widget(), 1, 0, 1, 1);

    // 存储：NVMe 已用寿命（有 NVMe SMART 时），否则显示磁盘数。
    let (storage_value, storage_unit, storage_status) = storage_metric(model);
    let storage_card = MetricCard::new(tr("存储健康", "Storage health"), storage_unit);
    storage_card.set_value(&storage_value);
    storage_card.set_status(storage_status);
    grid.attach(&storage_card.widget(), 2, 0, 1, 1);

    let network_card = MetricCard::new(tr("网络接口", "Network interfaces"), tr("个（UP）", "up"));
    network_card.set_value(&format!(
        "{}",
        model.networks.iter().filter(|net| net.up).count()
    ));
    grid.attach(&network_card.widget(), 0, 1, 1, 1);

    let device_card = MetricCard::new(tr("设备节点", "Device nodes"), tr("个", ""));
    device_card.set_value(&format!("{}", model.len()));
    grid.attach(&device_card.widget(), 1, 1, 1, 1);

    let pci_card = MetricCard::new(tr("PCI / USB", "PCI / USB"), tr("个", ""));
    pci_card.set_value(&format!(
        "{} / {}",
        model.count(DeviceClass::Pci),
        model.count(DeviceClass::Usb)
    ));
    grid.attach(&pci_card.widget(), 2, 1, 1, 1);
    if let Some(battery) = &model.battery {
        grid.attach(&battery_card::build(battery), 0, 2, 1, 1);
    }
    if let Some(gpu) = &model.gpu {
        grid.attach(&gpu_card::build(gpu), 1, 2, 1, 1);
    }
    if let Some(nvidia) = &model.nvidia {
        grid.attach(&gpu_card::build_nvidia(nvidia), 2, 2, 1, 1);
    }
    container.append(&grid);
    let pinned_card = PinnedCard::build(pinned, &model.sensors);
    container.append(&pinned_card.widget());

    let lower = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    lower.set_margin_top(8);
    let system = gtk::Box::new(gtk::Orientation::Vertical, 6);
    system.set_hexpand(true);
    system.set_valign(gtk::Align::Start);
    system.append(&section(tr("系统信息", "System information")));
    system.append(&system_info_card::build(model));
    lower.append(&system);
    lower.append(&distribution::card(model));
    container.append(&lower);

    OverviewPage {
        temp: Some(temp_card),
        pinned: pinned_card,
    }
}

fn max_temperature(model: &HardwareModel) -> Option<f64> {
    model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature)
        .map(|sensor| sensor.value)
        .fold(None, |best, value| {
            Some(best.map_or(value, |current: f64| current.max(value)))
        })
}

fn memory_bytes(model: &HardwareModel) -> u64 {
    model
        .smbios
        .as_ref()
        .map(|smbios| {
            smbios
                .memory
                .iter()
                .filter(|memory| memory.installed)
                .map(|memory| memory.size_bytes)
                .sum()
        })
        .unwrap_or(0)
}

fn storage_metric(model: &HardwareModel) -> (String, &'static str, &'static str) {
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

fn smart_status(used: u8) -> &'static str {
    if used <= 5 {
        "good"
    } else if used <= 20 {
        "warn"
    } else {
        "bad"
    }
}

fn temp_status(value: f64) -> &'static str {
    if value < 60.0 {
        "good"
    } else if value < 80.0 {
        "warn"
    } else {
        "bad"
    }
}
