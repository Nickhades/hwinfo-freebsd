//! 全屏交互 TUI（ratatui + crossterm）：Tab / 方向键 / 实时传感器 / 语言切换。

mod devices;
mod state;
mod ui;
mod ui_detail;
mod ui_overview;
mod ui_panels;
mod ui_system;

use std::io::{self, Stdout};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use core_rs::model::HardwareModel;

use state::{App, Tab};

pub fn run(model: HardwareModel) -> Result<(), String> {
    let mut stdout = io::stdout();
    enable_raw_mode().map_err(|err| format!("raw mode: {err}"))?;
    execute!(stdout, EnterAlternateScreen, crossterm::cursor::Hide)
        .map_err(|err| format!("alternate screen: {err}"))?;
    let guard = Guard;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|err| format!("terminal: {err}"))?;
    let mut app = App::new(model);
    let result = event_loop(&mut terminal, &mut app);
    drop(guard);
    result
}

struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = execute!(stdout, crossterm::cursor::Show, LeaveAlternateScreen);
    }
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
    app: &mut App,
) -> Result<(), String> {
    loop {
        terminal
            .draw(|frame| ui::draw(frame, app))
            .map_err(|err| format!("draw: {err}"))?;
        if event::poll(Duration::from_millis(100)).map_err(|err| format!("poll: {err}"))? {
            match event::read().map_err(|err| format!("read: {err}"))? {
                Event::Key(key) if key.kind == KeyEventKind::Press => {
                    if handle_key(app, key) {
                        break;
                    }
                }
                Event::Resize(_, _) => {}
                _ => {}
            }
        }
        if app.last_sensor.elapsed() >= Duration::from_secs(1) {
            app.update_sensors();
        }
    }
    Ok(())
}

fn handle_key(app: &mut App, key: KeyEvent) -> bool {
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        return true;
    }
    if app.show_help {
        if matches!(
            key.code,
            KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q')
        ) {
            app.show_help = false;
        }
        return false;
    }
    match key.code {
        KeyCode::Char('q') | KeyCode::Esc => return true,
        KeyCode::Char('?') => app.show_help = true,
        KeyCode::Tab => app.next_tab(),
        KeyCode::BackTab => app.prev_tab(),
        KeyCode::Char('1') => app.switch_tab(Tab::Overview),
        KeyCode::Char('2') => app.switch_tab(Tab::Sensors),
        KeyCode::Char('3') => app.switch_tab(Tab::Devices),
        KeyCode::Char('4') => app.switch_tab(Tab::Storage),
        KeyCode::Char('l') => app.toggle_language(),
        KeyCode::Char('a') => app.toggle_show_all(),
        KeyCode::Char('r') => app.refresh_all(),
        KeyCode::Char('g') => app.select_first(),
        KeyCode::Char('G') => app.select_last(),
        KeyCode::Down | KeyCode::Char('j') => app.move_selection(1),
        KeyCode::Up | KeyCode::Char('k') => app.move_selection(-1),
        KeyCode::PageDown => app.move_selection(10),
        KeyCode::PageUp => app.move_selection(-10),
        KeyCode::Home => app.select_first(),
        KeyCode::End => app.select_last(),
        _ => {}
    }
    false
}
