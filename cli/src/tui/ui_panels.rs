//! TUI 左列表 / 右详情面板。

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use core_rs::i18n::tr;

use super::state::{class_icon, sensor_unit, App, Tab};
use super::ui::{class_from_str, temp_color};

pub(super) fn split_body(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(38), Constraint::Percentage(62)])
        .split(area);
    list_panel(frame, app, chunks[0]);
    detail_panel(frame, app, chunks[1]);
}

pub(super) fn list_panel(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let title = match app.tab {
        Tab::Sensors => tr("传感器", "Sensors"),
        Tab::Devices => tr("设备拓扑", "Device topology"),
        Tab::Storage => tr("磁盘", "Disks"),
        Tab::Overview => tr("概览", "Overview"),
    };
    let items: Vec<ListItem<'_>> = match app.tab {
        Tab::Sensors => app
            .model
            .sensors
            .iter()
            .map(|sensor| {
                ListItem::new(Line::from(vec![
                    Span::styled(sensor.name.clone(), Style::default().fg(Color::Gray)),
                    Span::raw("  "),
                    Span::styled(
                        format!("{:.1} {}", sensor.value, sensor_unit(sensor.kind)),
                        Style::default().fg(temp_color(sensor.value, sensor.kind)),
                    ),
                ]))
            })
            .collect(),
        Tab::Devices => app
            .devices
            .iter()
            .map(|row| {
                ListItem::new(Line::from(vec![
                    Span::raw("  ".repeat(row.depth)),
                    Span::styled(
                        format!("{} ", class_icon(class_from_str(row.class))),
                        Style::default().fg(Color::Cyan),
                    ),
                    Span::styled(row.name.clone(), Style::default().fg(Color::White)),
                    Span::raw("  "),
                    Span::styled(row.class.to_owned(), Style::default().fg(Color::DarkGray)),
                ]))
            })
            .collect(),
        Tab::Storage => app
            .model
            .storage
            .iter()
            .map(|disk| {
                ListItem::new(Line::from(vec![
                    Span::styled(disk.name.clone(), Style::default().fg(Color::White)),
                    Span::raw("  "),
                    Span::styled(
                        format!(
                            "{:.1} GiB",
                            disk.size_bytes.unwrap_or(0) as f64 / 1024.0 / 1024.0 / 1024.0
                        ),
                        Style::default().fg(Color::Gray),
                    ),
                ]))
            })
            .collect(),
        Tab::Overview => Vec::new(),
    };
    let count = items.len();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(format!(" {title} ({count}) "));
    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("› ");
    let mut state = ListState::default();
    if count > 0 {
        state.select(Some(app.selected.min(count - 1)));
    }
    frame.render_stateful_widget(list, area, &mut state);
}

pub(super) fn detail_panel(frame: &mut Frame<'_>, app: &App, area: Rect) {
    let lines = match app.tab {
        Tab::Sensors => super::ui_detail::sensor_detail(app),
        Tab::Devices => super::ui_detail::device_detail(app),
        Tab::Storage => super::ui_detail::storage_detail(app),
        Tab::Overview => vec![Line::from(tr("概览", "Overview"))],
    };
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .title(format!(" {} ", tr("详情", "Details")));
    let paragraph = Paragraph::new(lines)
        .block(block)
        .wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}
