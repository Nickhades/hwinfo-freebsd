//! CLI 颜色与分隔线（尊重 NO_COLOR / 非 TTY）。

#[derive(Debug, Clone, Copy)]
pub struct Style {
    pub color: bool,
}

impl Style {
    pub fn detect(no_color: bool) -> Self {
        use std::io::IsTerminal;
        let disabled =
            no_color || std::env::var_os("NO_COLOR").is_some() || !std::io::stdout().is_terminal();
        Self { color: !disabled }
    }

    fn wrap(&self, code: &str, text: &str) -> String {
        if self.color {
            format!("\x1b[{code}m{text}\x1b[0m")
        } else {
            text.to_owned()
        }
    }

    pub fn title(&self, text: &str) -> String {
        self.wrap("1;36", text)
    }
    pub fn head(&self, text: &str) -> String {
        self.wrap("1;34", text)
    }
    pub fn dim(&self, text: &str) -> String {
        self.wrap("2", text)
    }
    pub fn good(&self, text: &str) -> String {
        self.wrap("32", text)
    }
    pub fn warn(&self, text: &str) -> String {
        self.wrap("33", text)
    }
    pub fn bad(&self, text: &str) -> String {
        self.wrap("31", text)
    }
    pub fn key(&self, text: &str) -> String {
        self.wrap("36", text)
    }
    pub fn bold(&self, text: &str) -> String {
        self.wrap("1", text)
    }

    pub fn rule(&self, label: &str) -> String {
        let line = "─".repeat(74usize.saturating_sub(label.chars().count() + 4));
        format!(
            "{} {} {}",
            self.dim("──"),
            self.head(label),
            self.dim(&line)
        )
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
