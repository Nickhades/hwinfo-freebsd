//! TUI 概览页：固定高度指标卡 + 系统信息，避免大块空白。

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use ratatui::Frame;

use core_rs::i18n::tr;
use core_rs::model::{HardwareModel, SensorKind};

use super::state::App;
use super::ui::cpu_avg;

pub(super) fn overview(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Length(6),
            Constraint::Min(8),
        ])
        .split(area);
    let top = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[0]);
    let model = &app.model;
    card(
        frame,
        top[0],
        tr("CPU 温度", "CPU temperature"),
        cpu_lines(model),
    );
    card(
        frame,
        top[1],
        tr("GPU 温度", "GPU temperature"),
        gpu_lines(model),
    );
    card(frame, top[2], tr("电池", "Battery"), battery_lines(model));
    let mid = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 3); 3])
        .split(rows[1]);
    card(
        frame,
        mid[0],
        tr("设备节点", "Device nodes"),
        device_lines(model),
    );
    card(frame, mid[1], tr("传感器", "Sensors"), sensor_lines(model));
    card(
        frame,
        mid[2],
        tr("网络接口", "Network interfaces"),
        network_lines(model),
    );
    frame.render_widget(
        Paragraph::new(super::ui_system::system_lines(model))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(format!(" {} ", tr("系统信息", "System information"))),
            )
            .wrap(Wrap { trim: true }),
        rows[2],
    );
}

fn card(frame: &mut Frame<'_>, area: Rect, title: &str, lines: Vec<Line<'static>>) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(format!(" {title} "));
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn cpu_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let temp = cpu_avg(model)
        .map(|v| format!("{v:.1} °C"))
        .unwrap_or_else(|| "—".to_owned());
    let cores = model.count(core_rs::model::DeviceClass::Cpu);
    let brand = model
        .cpu
        .as_ref()
        .map(|cpu| cpu.brand.as_str())
        .unwrap_or("-");
    vec![
        Line::from(Span::styled(
            temp,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{}: {cores}", tr("逻辑核心", "logical cores"))),
        Line::from(Span::styled(
            brand.to_owned(),
            Style::default().fg(Color::DarkGray),
        )),
    ]
}

fn gpu_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let temp = model
        .gpu
        .as_ref()
        .and_then(|g| g.temp_c)
        .map(|v| format!("{v:.1} °C"))
        .unwrap_or_else(|| "—".to_owned());
    let load = model
        .gpu
        .as_ref()
        .and_then(|g| g.load_pct)
        .map(|v| format!("{v}%"))
        .unwrap_or_else(|| "—".to_owned());
    let vram = model
        .gpu
        .as_ref()
        .map(|g| {
            format!(
                "{} / {} MB",
                g.vram_used_mb.unwrap_or(0),
                g.vram_total_mb.unwrap_or(0)
            )
        })
        .unwrap_or_else(|| "—".to_owned());
    vec![
        Line::from(Span::styled(
            temp,
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!(
            "{}: {load}   {}",
            tr("负载", "Load"),
            tr("显存", "VRAM")
        )),
        Line::from(Span::styled(vram, Style::default().fg(Color::DarkGray))),
    ]
}

fn battery_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let Some(battery) = &model.battery else {
        return vec![Line::from(tr("未检测到电池", "No battery detected"))];
    };
    let capacity = battery.capacity_percent.unwrap_or(0.0);
    let health = battery
        .health_percent
        .map(|v| format!("{v:.1}%"))
        .unwrap_or_else(|| "—".to_owned());
    let cycles = battery
        .cycle_count
        .map(|v| v.to_string())
        .unwrap_or_else(|| "—".to_owned());
    vec![
        Line::from(Span::styled(
            format!("{capacity:.1}%"),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{}: {health}", tr("健康度", "Health"))),
        Line::from(format!("{}: {cycles}", tr("循环", "Cycles"))),
    ]
}

fn device_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled(
            model.len().to_string(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!(
            "PCI {} · USB {}",
            model.count(core_rs::model::DeviceClass::Pci),
            model.count(core_rs::model::DeviceClass::Usb)
        )),
        Line::from(format!(
            "{}: {}",
            tr("存储磁盘", "Storage disks"),
            model.storage.len()
        )),
    ]
}

fn sensor_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let max_temp = model
        .sensors
        .iter()
        .filter(|s| s.kind == SensorKind::Temperature)
        .map(|s| s.value)
        .reduce(f64::max)
        .unwrap_or(0.0);
    let fans = model
        .sensors
        .iter()
        .filter(|s| s.kind == SensorKind::Fan)
        .count();
    vec![
        Line::from(Span::styled(
            model.sensors.len().to_string(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!(
            "{}: {:.1} °C",
            tr("最高温度", "Max temp"),
            max_temp
        )),
        Line::from(format!("{}: {fans}", tr("风扇", "Fans"))),
    ]
}

fn network_lines(model: &HardwareModel) -> Vec<Line<'static>> {
    let up = model.networks.iter().filter(|n| n.up).count();
    let names = model
        .networks
        .iter()
        .map(|n| n.name.clone())
        .collect::<Vec<_>>()
        .join(", ");
    vec![
        Line::from(Span::styled(
            up.to_string(),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(format!("{}: {}", tr("状态 UP", "UP"), up)),
        Line::from(Span::styled(names, Style::default().fg(Color::DarkGray))),
    ]
}
