//! TUI 设备/传感器/存储详情。

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use core_rs::i18n::tr;

use super::state::{sensor_unit, App};

pub(super) fn device_detail(app: &App) -> Vec<Line<'static>> {
    let Some(device) = app.selected_device() else {
        return vec![Line::from(tr("未选择设备", "No device selected"))];
    };
    let mut lines = vec![
        Line::from(Span::styled(
            device
                .name
                .clone()
                .unwrap_or_else(|| "(unnamed)".to_owned()),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!(
            "{}: {}",
            tr("分类", "Class"),
            device.class.as_str()
        )),
        Line::from(format!(
            "{}: {}",
            tr("驱动", "Driver"),
            device.driver.as_deref().unwrap_or("-")
        )),
        Line::from(format!(
            "{}: {}",
            tr("描述", "Description"),
            device.desc.as_deref().unwrap_or("-")
        )),
        Line::from(format!(
            "{}: {}",
            tr("位置", "Location"),
            device.location.as_deref().unwrap_or("-")
        )),
    ];
    if let Some(pci) = &device.pci {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr("PCI 配置空间", "PCI config space"),
            Style::default().fg(Color::Yellow),
        )));
        lines.push(Line::from(format!(
            "ID: {:04x}:{:04x} rev {:02x}",
            pci.vendor_id, pci.device_id, pci.revision
        )));
        lines.push(Line::from(format!(
            "{}: {} (0x{:06x})",
            tr("类名", "Class name"),
            pci.class_name,
            pci.class_code
        )));
        lines.push(Line::from(format!(
            "BDF: {:04x}:{:02x}:{:02x}.{}",
            pci.domain, pci.bus, pci.slot, pci.func
        )));
        if let Some(link) = pci.link {
            lines.push(Line::from(format!(
                "PCIe {} x{}",
                link.generation(),
                link.width
            )));
        }
        for (i, bar) in pci.bars.iter().enumerate() {
            lines.push(Line::from(format!(
                "BAR{i}: 0x{:x} ({})",
                bar.base,
                if bar.is_io {
                    "io"
                } else if bar.is_mem64 {
                    "mem64"
                } else {
                    "mem32"
                }
            )));
        }
    }
    if let Some(nvme) = &device.nvme {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            tr("NVMe SMART", "NVMe SMART"),
            Style::default().fg(Color::Yellow),
        )));
        lines.push(Line::from(format!(
            "{}: {:.1} °C · {}% wear",
            tr("温度", "Temperature"),
            nvme.smart.temperature_celsius,
            nvme.smart.percentage_used
        )));
    }
    if let Some(note) = &device.depth_note {
        lines.push(Line::from(Span::styled(
            note.clone(),
            Style::default().fg(Color::Yellow),
        )));
    }
    lines
}

pub(super) fn sensor_detail(app: &App) -> Vec<Line<'static>> {
    let Some(sensor) = app.model.sensors.get(app.selected) else {
        return vec![Line::from(tr("未选择传感器", "No sensor selected"))];
    };
    vec![
        Line::from(Span::styled(
            sensor.name.clone(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{}: {}", tr("类型", "Kind"), sensor.kind.as_str())),
        Line::from(format!(
            "{}: {:.2} {}",
            tr("读数", "Value"),
            sensor.value,
            sensor_unit(sensor.kind)
        )),
        Line::from(format!(
            "{}: {}",
            tr("标签", "Label"),
            sensor.label.as_deref().unwrap_or("-")
        )),
    ]
}

pub(super) fn storage_detail(app: &App) -> Vec<Line<'static>> {
    let Some(disk) = app.selected_storage() else {
        return vec![Line::from(tr("未选择磁盘", "No disk selected"))];
    };
    let mut lines = vec![
        Line::from(Span::styled(
            disk.name.clone(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!(
            "{}: {} GiB",
            tr("容量", "Capacity"),
            disk.size_bytes.unwrap_or(0) as f64 / 1024.0 / 1024.0 / 1024.0
        )),
        Line::from(format!(
            "{}: {}",
            tr("驱动", "Driver"),
            disk.driver.as_deref().unwrap_or("-")
        )),
    ];
    if let Some(interface) = &disk.interface {
        lines.push(Line::from(format!(
            "{}: {}",
            tr("物理接口", "Physical"),
            interface.physical.as_deref().unwrap_or("-")
        )));
        lines.push(Line::from(format!(
            "{}: {}",
            tr("总线通道", "Transport"),
            interface.transport.as_deref().unwrap_or("-")
        )));
        lines.push(Line::from(format!(
            "{}: {}",
            tr("通信协议", "Protocol"),
            interface.protocol.as_deref().unwrap_or("-")
        )));
        if let Some(note) = &interface.note {
            lines.push(Line::from(Span::styled(
                note.clone(),
                Style::default().fg(Color::Yellow),
            )));
        }
    }
    match &disk.smart {
        Some(smart) => {
            lines.push(Line::from(""));
            lines.push(Line::from(Span::styled(
                tr("SMART", "SMART"),
                Style::default().fg(Color::Yellow),
            )));
            lines.push(Line::from(format!(
                "{}: {} °C · {} h",
                tr("温度", "Temperature"),
                smart.temperature_celsius.unwrap_or(0),
                smart.power_on_hours.unwrap_or(0)
            )));
            lines.push(Line::from(format!(
                "{}: {}",
                tr("磨损", "Wear"),
                smart.wear_leveling.unwrap_or(0)
            )));
        }
        None => {
            if let Some(note) = &disk.smart_note {
                lines.push(Line::from(Span::styled(
                    note.clone(),
                    Style::default().fg(Color::Yellow),
                )));
            }
        }
    }
    for partition in &disk.partitions {
        lines.push(Line::from(format!(
            "{}  {:.1} MiB",
            partition.name,
            partition.size_bytes as f64 / 1024.0 / 1024.0
        )));
    }
    lines
}
