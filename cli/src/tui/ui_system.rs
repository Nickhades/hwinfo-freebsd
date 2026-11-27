//! TUI 概览系统信息区块。

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};

use core_rs::i18n::tr;
use core_rs::model::HardwareModel;

use super::ui::cpu_avg;

pub(super) fn system_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let mut lines = vec![];
    if let Some(smbios) = &model.smbios {
        lines.push(Line::from(vec![
            Span::styled(tr("系统", "System"), Style::default().fg(Color::DarkGray)),
            Span::raw(": "),
            Span::styled(
                format!(
                    "{} {}",
                    smbios.system.manufacturer.as_deref().unwrap_or("-"),
                    smbios.system.product.as_deref().unwrap_or("-")
                ),
                Style::default().fg(Color::White),
            ),
        ]));
        lines.push(Line::from(format!(
            "BIOS: {} {}",
            smbios.bios.vendor.as_deref().unwrap_or("-"),
            smbios.bios.version.as_deref().unwrap_or("-")
        )));
        lines.push(Line::from(format!(
            "{}: {} · SMBIOS {}.{}",
            tr("主板", "Board"),
            smbios.board.product.as_deref().unwrap_or("-"),
            smbios.table_major,
            smbios.table_minor
        )));
        let memory: u64 = smbios
            .memory
            .iter()
            .filter(|m| m.installed)
            .map(|m| m.size_bytes)
            .sum();
        if memory > 0 {
            lines.push(Line::from(format!(
                "{}: {:.1} GiB",
                tr("内存", "Memory"),
                memory as f64 / 1024.0 / 1024.0 / 1024.0
            )));
        }
    } else {
        lines.push(Line::from(tr("SMBIOS 不可用", "SMBIOS unavailable")));
    }
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        tr("健康摘要", "Health summary"),
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD),
    )));
    if let Some(cpu) = cpu_avg(model) {
        lines.push(Line::from(format!(
            "CPU: {cpu:.1} °C · {} cores",
            model.count(core_rs::model::DeviceClass::Cpu)
        )));
    }
    if let Some(gpu) = &model.gpu {
        if let Some(temp) = gpu.temp_c {
            lines.push(Line::from(format!(
                "GPU: {temp:.1} °C · {}% load",
                gpu.load_pct.unwrap_or(0)
            )));
        }
    }
    if let Some(battery) = &model.battery {
        lines.push(Line::from(format!(
            "{}: {:.1}%",
            tr("电池", "Battery"),
            battery.capacity_percent.unwrap_or(0.0)
        )));
    }
    lines
}
