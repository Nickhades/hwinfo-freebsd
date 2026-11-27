//! 详情面板公共小部件：标题 / 小节 / 字段行 / 警告条 / 灰字降级提示。

use gtk::prelude::*;
use gtk4 as gtk;

/// 清空容器全部子控件（重建详情页前调用）。
pub fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

/// 面板大标题。
pub fn title(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.add_css_class("title");
    label
}

/// 小节标题（强调色）。
pub fn section(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    label
}

/// 字段行：左侧字段名（固定宽度）+ 右侧可选择文本。
pub fn line(name: &str, value: &str) -> gtk::Box {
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

/// 黄色警告条（收集层降级说明）。
pub fn warn(container: &gtk::Box, text: &str) {
    let banner = gtk::Label::new(Some(&format!("⚠ {text}")));
    banner.set_xalign(0.0);
    banner.set_wrap(true);
    banner.add_css_class("warn-banner");
    container.append(&banner);
}

/// 灰色降级提示（无数据 / 需要 root 等），只用文字，不弹对话框。
pub fn muted(container: &gtk::Box, text: &str) {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.add_css_class("muted");
    container.append(&label);
}

/// `Option<String>` 的展示兜底。
pub fn opt(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("-")
}

/// 人类可读容量：1024 进制，字节单位不带小数。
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
