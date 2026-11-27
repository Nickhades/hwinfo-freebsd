//! 系统总览：SMBIOS / 传感器卡片 / 网络 / 统计（未选中设备时展示）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, SensorKind};

use super::detail_common::{clear, format_bytes, line, opt, section, title, warn};
use super::sensor_card::{sensor_card, SensorCard};

/// 传感器短名：CPU Core0 / AMD Core0 / ACPI tz0，兜底取名称最后两段。
fn card_display(name: &str) -> String {
    if let Some(core) = name
        .strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
    {
        return format!("CPU Core{core}");
    }
    if let Some(rest) = name.strip_prefix("dev.amdtemp.") {
        if let Some(core) = rest.split('.').find_map(|part| part.strip_prefix("core")) {
            return format!("AMD Core{core}");
        }
    }
    if let Some(zone) = name
        .strip_prefix("hw.acpi.thermal.")
        .and_then(|rest| rest.split('.').next())
    {
        return format!("ACPI {zone}");
    }
    let trimmed = name.strip_suffix(".temperature").unwrap_or(name);
    let mut tail: Vec<&str> = trimmed
        .split('.')
        .filter(|part| !part.is_empty())
        .rev()
        .take(2)
        .collect();
    tail.reverse();
    tail.join(".")
}

/// 未选中设备时的系统总览。
///
/// 返回值为主窗口登记的实时刷新卡片（传感器全名 → 卡片）。
pub fn overview(container: &gtk::Box, model: &HardwareModel) -> Vec<(String, SensorCard)> {
    clear(container);
    render_smbios(container, model);
    let cards = render_sensors(container, model);
    render_networks(container, model);
    render_stats(container, model);
    cards
}

/// SMBIOS：系统 / BIOS / 主板 / 内存条。
fn render_smbios(container: &gtk::Box, model: &HardwareModel) {
    match &model.smbios {
        Some(smbios) => {
            container.append(&section("SMBIOS"));
            container.append(&title(&format!(
                "{} {}",
                opt(&smbios.system.manufacturer),
                opt(&smbios.system.product)
            )));
            let meta = gtk::Label::new(Some(&format!(
                "BIOS {} {} ({}) · 主板 {} {} · SMBIOS {}.{} entry=v{}",
                opt(&smbios.bios.vendor),
                opt(&smbios.bios.version),
                opt(&smbios.bios.date),
                opt(&smbios.board.manufacturer),
                opt(&smbios.board.product),
                smbios.table_major,
                smbios.table_minor,
                smbios.entry_point_type,
            )));
            meta.set_xalign(0.0);
            meta.set_wrap(true);
            meta.add_css_class("subtitle");
            container.append(&meta);
            if let Some(note) = &smbios.note {
                warn(container, note);
            }
            if !smbios.memory.is_empty() {
                container.append(&section("内存"));
                for memory in &smbios.memory {
                    container.append(&line(
                        memory.locator.as_deref().unwrap_or("-"),
                        &format!(
                            "{} · {} · {} MT/s{}",
                            format_bytes(memory.size_bytes),
                            memory.type_name(),
                            memory.speed_mts,
                            if memory.installed {
                                ""
                            } else {
                                " · 空槽位"
                            }
                        ),
                    ));
                }
            }
        }
        None => container.append(&title("SMBIOS 不可用")),
    }
}

/// 传感器：最多 4 张半环温度卡片；读数由主窗口每 2 秒定时刷新。
fn render_sensors(container: &gtk::Box, model: &HardwareModel) -> Vec<(String, SensorCard)> {
    container.append(&section("传感器"));
    let temperatures: Vec<_> = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature)
        .collect();
    let mut cards = Vec::new();
    if temperatures.is_empty() {
        container.append(&line("sensors", "无可用读数"));
        return cards;
    }
    let flow = gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .min_children_per_line(1)
        .max_children_per_line(2)
        .homogeneous(true)
        .row_spacing(8)
        .column_spacing(8)
        .build();
    for sensor in temperatures.iter().take(4) {
        let display = card_display(&sensor.name);
        let card = sensor_card(&sensor.name, &display, sensor.value);
        flow.insert(&card.widget(), -1);
        cards.push((sensor.name.clone(), card));
    }
    container.append(&flow);
    if temperatures.len() > cards.len() {
        container.append(&line(
            "其余",
            &format!("另有 {} 个温度读数未展示", temperatures.len() - cards.len()),
        ));
    }
    cards
}

/// 网络接口摘要。
fn render_networks(container: &gtk::Box, model: &HardwareModel) {
    container.append(&section("网络"));
    for interface in &model.networks {
        container.append(&line(
            &interface.name,
            &format!(
                "{} · MTU {} · {}{}",
                opt(&interface.mac),
                interface.mtu,
                if interface.up { "UP" } else { "DOWN" },
                if interface.running { " · RUNNING" } else { "" }
            ),
        ));
    }
}

/// 设备 / USB / 存储计数。
fn render_stats(container: &gtk::Box, model: &HardwareModel) {
    container.append(&section("统计"));
    container.append(&line(
        "设备",
        &format!(
            "{} 台（PCI {} / USB {} / CPU {}）",
            model.len(),
            model.count(core_rs::model::DeviceClass::Pci),
            model.count(core_rs::model::DeviceClass::Usb),
            model.count(core_rs::model::DeviceClass::Cpu)
        ),
    ));
    container.append(&line(
        "USB",
        &format!("{} 个设备（root 才可枚举）", model.usb_devices.len()),
    ));
    container.append(&line(
        "存储",
        &format!("{} 块磁盘（含 GEOM 分区）", model.storage.len()),
    ));
}
