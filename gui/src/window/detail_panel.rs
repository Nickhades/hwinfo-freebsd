//! 右侧详情面板：按需渲染（选中设备后才展开深度信息）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, SensorKind};

use super::tree_view::{RowData, RowKind};
use crate::widgets::sensor_card::{sensor_card, SensorCard};
use crate::widgets::smart_bar::smart_bar;

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn title(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.add_css_class("title");
    label
}

fn section(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    label
}

fn line(name: &str, value: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let key = gtk::Label::new(Some(name));
    key.set_xalign(0.0);
    key.set_width_chars(12);
    key.add_css_class("field-name");
    let val = gtk::Label::new(Some(value));
    val.set_xalign(0.0);
    val.set_selectable(true);
    val.set_wrap(true);
    val.set_hexpand(true);
    val.add_css_class("field-value");
    row.append(&key);
    row.append(&val);
    row
}

fn warn(container: &gtk::Box, text: &str) {
    let banner = gtk::Label::new(Some(&format!("⚠ {text}")));
    banner.set_xalign(0.0);
    banner.set_wrap(true);
    banner.add_css_class("warn-banner");
    container.append(&banner);
}

fn opt(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("-")
}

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
                            crate::window::detail_panel::format_bytes(memory.size_bytes),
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

    // 传感器：最多 4 张半环温度卡片；读数由主窗口每 2 秒定时刷新。
    container.append(&section("传感器"));
    let temperatures: Vec<_> = model
        .sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature)
        .collect();
    let mut cards = Vec::new();
    if temperatures.is_empty() {
        container.append(&line("sensors", "无可用读数"));
    } else {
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
    }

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

    cards
}

/// 选中设备/ USB 设备后的详情。
pub fn render(container: &gtk::Box, model: &HardwareModel, row: &RowData) {
    clear(container);
    match row.kind {
        RowKind::Usb => render_usb(container, model, row.index),
        RowKind::Device => render_device(container, model, row.index),
    }
}

fn render_usb(container: &gtk::Box, model: &HardwareModel, index: usize) {
    let Some(usb) = model.usb_devices.get(index) else {
        container.append(&title("USB 设备不存在"));
        return;
    };
    container.append(&title(&usb.display_name()));
    container.append(&line("VID:PID", &usb.vendor_product()));
    container.append(&line(
        "总线地址",
        &format!("bus {} · addr {}", usb.bus, usb.address),
    ));
    container.append(&line(
        "类型",
        &format!(
            "{:02x}/{:02x}/{:02x}{}",
            usb.class_code,
            usb.subclass,
            usb.protocol,
            if usb.is_hub() { " (hub)" } else { "" }
        ),
    ));
    container.append(&line("速率", usb.speed_name()));
    container.append(&line("厂商", opt(&usb.manufacturer)));
    container.append(&line("产品", opt(&usb.product)));
    container.append(&line("序列号", opt(&usb.serial)));
    container.append(&line("说明", "USB 描述符读取需要 root；非 root 时列表为空"));
}

fn render_device(container: &gtk::Box, model: &HardwareModel, index: usize) {
    let Some(device) = model.devices.get(index) else {
        container.append(&title("设备不存在"));
        return;
    };
    container.append(&title(device.name.as_deref().unwrap_or("(未命名设备)")));
    container.append(&line("分类", device.class.as_str()));
    container.append(&line("驱动", opt(&device.driver)));
    container.append(&line("描述", opt(&device.desc)));
    container.append(&line("位置", opt(&device.location)));
    container.append(&line("深度", device.depth.as_str()));

    if let Some(note) = &device.depth_note {
        warn(container, note);
    }
    if let Some(pci) = &device.pci {
        container.append(&section("PCI 配置空间"));
        container.append(&line(
            "ID",
            &format!(
                "{:04x}:{:04x} rev {:02x}",
                pci.vendor_id, pci.device_id, pci.revision
            ),
        ));
        container.append(&line(
            "类名",
            &format!("{} (0x{:06x})", pci.class_name, pci.class_code),
        ));
        container.append(&line(
            "BDF",
            &format!("{}:{}.{}", pci.bus, pci.slot, pci.func),
        ));
        if let Some(link) = pci.link {
            container.append(&line(
                "PCIe 链路",
                &format!("{} · x{}", link.generation(), link.width),
            ));
        }
        for (bar_index, bar) in pci.bars.iter().enumerate() {
            let kind = if bar.is_io {
                "io"
            } else if bar.is_mem64 {
                "mem64"
            } else {
                "mem32"
            };
            container.append(&line(
                &format!("BAR{bar_index}"),
                &format!(
                    "0x{:x} ({kind}{})",
                    bar.base,
                    if bar.prefetchable { ",pref" } else { "" }
                ),
            ));
        }
    } else if device.class == core_rs::model::DeviceClass::Pci {
        container.append(&section("PCI 配置空间"));
        container.append(&line("状态", "点击后按需加载；需要 root"));
    }

    if let Some(nvme) = &device.nvme {
        container.append(&section("NVMe SMART"));
        container.append(&line(
            "型号",
            &format!(
                "{} · FW {}",
                nvme.controller.model, nvme.controller.firmware
            ),
        ));
        container.append(&line(
            "容量",
            &format!(
                "{} · {}B sector",
                format_bytes(nvme.controller.namespace_size),
                nvme.controller.sector_size
            ),
        ));
        container.append(&line(
            "温度",
            &format!(
                "{:.2} °C ({} K)",
                nvme.smart.temperature_celsius, nvme.smart.temperature_kelvin
            ),
        ));
        container.append(&line("磨损", &format!("{}%", nvme.smart.percentage_used)));
        container.append(&smart_bar(
            f64::from(nvme.smart.percentage_used) / 100.0,
            &format!("已用寿命 {}%", nvme.smart.percentage_used),
        ));
        container.append(&line(
            "可用备用",
            &format!(
                "{}% (阈值 {}%)",
                nvme.smart.available_spare, nvme.smart.available_spare_threshold
            ),
        ));
        container.append(&smart_bar(
            f64::from(nvme.smart.available_spare) / 100.0,
            "可用备用",
        ));
        container.append(&line(
            "告警",
            if nvme.smart.critical_warning.any() {
                "存在 critical_warning"
            } else {
                "正常 (0x00)"
            },
        ));
        container.append(&line(
            "累计读写",
            &format!(
                "{} units read / {} units written",
                nvme.smart.data_units_read, nvme.smart.data_units_written
            ),
        ));
        container.append(&line(
            "通电",
            &format!(
                "{} 小时 · 不安全关机 {}",
                nvme.smart.power_on_hours, nvme.smart.unsafe_shutdowns
            ),
        ));
    }
}

pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}
