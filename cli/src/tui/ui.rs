//! TUI 绘制：Header / Tab / 左侧列表 / 右侧详情 / 帮助浮层。

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Tabs, Wrap};
use ratatui::Frame;

use core_rs::i18n::tr;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind};

use super::state::{is_cpu_temp, App, Tab};

pub fn draw(frame: &mut Frame<'_>, app: &App) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(2),
        ])
        .split(area);
    header(frame, app, chunks[0]);
    match app.tab {
        Tab::Overview => super::ui_overview::overview(frame, app, chunks[1]),
        _ => super::ui_panels::split_body(frame, app, chunks[1]),
    }
    footer(frame, app, chunks[2]);
    if app.show_help {
        help(frame, area);
    }
}

fn header(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Cyan))
        .title(Span::styled(
            format!(
                " FreeBSD HWINFO {} · {} ",
                env!("CARGO_PKG_VERSION"),
                if core_rs::i18n::is_en() {
                    "EN"
                } else {
                    "中文"
                }
            ),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let tabs = Tabs::new(Tab::ALL.iter().map(|tab| Line::from(tab.title())))
        .select(app.tab.index())
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::raw(" │ "));
    frame.render_widget(tabs, inner);
}

fn footer(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let text = Line::from(vec![
        Span::styled(
            " Tab/⇧Tab ",
            Style::default().fg(Color::Black).bg(Color::DarkGray),
        ),
        Span::raw(format!("{}  ", tr("切换", "switch"))),
        Span::styled(
            " ↑↓/jk ",
            Style::default().fg(Color::Black).bg(Color::DarkGray),
        ),
        Span::raw(format!("{}  ", tr("选择", "select"))),
        Span::styled(" r ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
        Span::raw(format!("{}  ", tr("重采", "refresh"))),
        Span::styled(" l ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
        Span::raw(format!("{}  ", tr("语言", "language"))),
        Span::styled(" a ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
        Span::raw(format!("{}  ", tr("内部", "all"))),
        Span::styled(" ? ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
        Span::raw(format!("{}  ", tr("帮助", "help"))),
        Span::styled(" q ", Style::default().fg(Color::Black).bg(Color::DarkGray)),
        Span::raw(tr("退出", "quit")),
    ]);
    let block = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(Span::styled(
            format!(" {} ", app.status),
            Style::default().fg(Color::Gray),
        ));
    frame.render_widget(Paragraph::new(text).block(block), area);
}

fn help(frame: &mut Frame<'_>, area: Rect) {
    let popup = centered(area, 62, 16);
    frame.render_widget(Clear, popup);
    let lines = vec![
        Line::from(Span::styled(
            tr("快捷键", "Key bindings"),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(tr(
            "Tab / Shift+Tab   切换 Tab",
            "Tab / Shift+Tab   switch tab",
        )),
        Line::from(tr(
            "1..4              概览/传感器/设备/存储",
            "1..4              Overview/Sensors/Devices/Storage",
        )),
        Line::from(tr(
            "↑↓ / j k          选择行",
            "↑↓ / j k          select row",
        )),
        Line::from(tr("PgUp/PgDn Home/End 快速跳转", "PgUp/PgDn Home/End jump")),
        Line::from(tr(
            "r                 重新采集设备树",
            "r                 recollect device tree",
        )),
        Line::from(tr(
            "l                 中文 / English",
            "l                 Chinese / English",
        )),
        Line::from(tr(
            "?                 显示/关闭帮助",
            "?                 toggle help",
        )),
        Line::from(tr("q / Esc           退出", "q / Esc           quit")),
    ];
    frame.render_widget(
        Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title(" Help "))
            .wrap(Wrap { trim: true }),
        popup,
    );
}

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length((area.height.saturating_sub(height)) / 2),
            Constraint::Length(height),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length((area.width.saturating_sub(width)) / 2),
            Constraint::Length(width),
        ])
        .split(vertical[1]);
    horizontal[1]
}

pub(super) fn temp_color(value: f64, kind: SensorKind) -> Color {
    if kind != SensorKind::Temperature {
        return Color::Gray;
    }
    if value >= 80.0 {
        Color::Red
    } else if value >= 60.0 {
        Color::Yellow
    } else {
        Color::Green
    }
}

pub(super) fn cpu_avg(model: &HardwareModel) -> Option<f64> {
    let values: Vec<f64> = model
        .sensors
        .iter()
        .filter(|s| is_cpu_temp(s))
        .map(|s| s.value)
        .collect();
    if values.is_empty() {
        None
    } else {
        Some(values.iter().sum::<f64>() / values.len() as f64)
    }
}

pub(super) fn class_from_str(name: &str) -> DeviceClass {
    match name {
        "cpu" => DeviceClass::Cpu,
        "pci" => DeviceClass::Pci,
        "usb" => DeviceClass::Usb,
        "storage" => DeviceClass::Storage,
        _ => DeviceClass::Unknown,
    }
}
