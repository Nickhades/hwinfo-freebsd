//! TUI 概览页卡片。

use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use core_rs::i18n::tr;

use core_rs::model::HardwareModel;

use super::state::App;
use super::ui::cpu_avg;

pub(super) fn overview(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(28),
            Constraint::Percentage(28),
            Constraint::Percentage(44),
        ])
        .split(area);
    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[0]);
    metric(
        frame,
        top[0],
        tr("CPU 温度", "CPU temperature"),
        &cpu_avg(&app.model)
            .map(|v| format!("{v:.1} °C"))
            .unwrap_or_else(|| "—".to_owned()),
    );
    metric(
        frame,
        top[1],
        tr("GPU 温度", "GPU temperature"),
        &app.model
            .gpu
            .as_ref()
            .and_then(|g| g.temp_c)
            .map(|v| format!("{v:.1} °C"))
            .unwrap_or_else(|| "—".to_owned()),
    );
    metric(
        frame,
        top[2],
        tr("电池", "Battery"),
        &app.model
            .battery
            .as_ref()
            .and_then(|b| b.capacity_percent)
            .map(|v| format!("{v:.1}%"))
            .unwrap_or_else(|| "—".to_owned()),
    );
    let mid = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[1]);
    metric(
        frame,
        mid[0],
        tr("设备节点", "Device nodes"),
        &app.model.devices.len().to_string(),
    );
    metric(
        frame,
        mid[1],
        tr("传感器", "Sensors"),
        &app.model.sensors.len().to_string(),
    );
    metric(
        frame,
        mid[2],
        tr("网络接口", "Network interfaces"),
        &app.model
            .networks
            .iter()
            .filter(|n| n.up)
            .count()
            .to_string(),
    );
    let system = smbios_lines(&app.model);
    frame.render_widget(
        Paragraph::new(system)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" {} ", tr("系统信息", "System information"))),
            )
            .wrap(Wrap { trim: true }),
        rows[2],
    );
}

fn metric(frame: &mut Frame<'_>, area: Rect, title: &str, value: &str) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(format!(" {title} "));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    frame.render_widget(
        Paragraph::new(Line::from(Span::styled(
            value.to_owned(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )))
        .alignment(Alignment::Center),
        inner,
    );
}

fn smbios_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let Some(smbios) = &model.smbios else {
        return vec![Line::from(tr("SMBIOS 不可用", "SMBIOS unavailable"))];
    };
    vec![
        Line::from(format!(
            "{} {}",
            tr("系统", "System"),
            smbios.system.product.as_deref().unwrap_or("-")
        )),
        Line::from(format!(
            "BIOS {} {}",
            smbios.bios.vendor.as_deref().unwrap_or("-"),
            smbios.bios.version.as_deref().unwrap_or("-")
        )),
        Line::from(format!(
            "{} {} · SMBIOS {}.{}",
            tr("主板", "Board"),
            smbios.board.product.as_deref().unwrap_or("-"),
            smbios.table_major,
            smbios.table_minor
        )),
        Line::from(format!(
            "{} {} °C",
            tr("CPU", "CPU"),
            cpu_avg(model)
                .map(|v| format!("{v:.1}"))
                .unwrap_or_else(|| "—".to_owned())
        )),
    ]
}
