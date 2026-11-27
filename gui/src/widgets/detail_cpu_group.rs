//! CPU 聚合行详情：展示逻辑核数量、温度范围与原始节点说明。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

use super::detail_common::{clear, line, section, title};

pub fn render(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    container.append(&title("CPU 核心聚合"));

    let cpus: Vec<_> = model
        .devices
        .iter()
        .filter(|device| device.class == DeviceClass::Cpu)
        .collect();
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.add_css_class("card");
    card.append(&line("逻辑核心", &format!("{}", cpus.len())));
    if let Some(first) = cpus.first() {
        card.append(&line("驱动", first.driver.as_deref().unwrap_or("cpu")));
        card.append(&line("描述", first.desc.as_deref().unwrap_or("ACPI CPU")));
    }
    let temps: Vec<f64> = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature)
        .map(|sensor| sensor.value)
        .collect();
    if let (Some(min), Some(max)) = (
        temps.iter().copied().reduce(f64::min),
        temps.iter().copied().reduce(f64::max),
    ) {
        card.append(&line("温度范围", &format!("{min:.1} – {max:.1} °C")));
    }
    container.append(&card);

    let hint = gtk::Label::new(Some(
        "这是 UI 层聚合：底层 devinfo 仍保留 cpu0…cpuN 共 N 个节点；\
         双击列表聚合行或打开工具栏“CPU 核心”开关可展开/折叠。",
    ));
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    hint.add_css_class("subtitle");
    container.append(&hint);

    container.append(&section("原始节点"));
    let names: Vec<&str> = cpus
        .iter()
        .filter_map(|device| device.name.as_deref())
        .collect();
    let node_row = gtk::Label::new(Some(&names.join(" · ")));
    node_row.set_xalign(0.0);
    node_row.set_wrap(true);
    node_row.set_selectable(true);
    node_row.add_css_class("field-value");
    container.append(&node_row);
}
