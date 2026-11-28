//! 详情面板公共小部件：标题 / 小节 / 字段行 / 警告条 / 灰字降级提示。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n;

/// 清空容器全部子控件（重建详情页前调用）。
pub fn clear(container: &gtk::Box) {
    crate::window::focus::clear_focus_if_inside(container);
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

/// 面板大标题。
pub fn title(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(&i18n::text(text)));
    label.set_xalign(0.0);
    label.set_wrap(true);
    label.add_css_class("title");
    label
}

/// 小节标题（强调色）。
pub fn section(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(&i18n::text(text)));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    label
}

/// 字段行：左侧字段名（固定宽度）+ 右侧可选择文本。
pub fn line(name: &str, value: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let key = gtk::Label::new(Some(&i18n::text(name)));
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
    let banner = gtk::Label::new(Some(&format!("⚠ {}", i18n::text(text))));
    banner.set_xalign(0.0);
    banner.set_wrap(true);
    banner.add_css_class("warn-banner");
    container.append(&banner);
}

/// 灰色降级提示（无数据 / 需要 root 等），只用文字，不弹对话框。
pub fn muted(container: &gtk::Box, text: &str) {
    let label = gtk::Label::new(Some(&i18n::text(text)));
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

/// 带标题边框的紧凑信息卡（HWiNFO 风格分组）。
pub fn frame(container: &gtk::Box, title_text: &str, child: &impl IsA<gtk::Widget>) {
    let text = i18n::text(title_text);
    let frame = gtk::Frame::new(Some(&text));
    frame.add_css_class("detail-frame");
    frame.set_child(Some(child));
    container.append(&frame);
}

/// 高密度字段网格：2/3 列 key-value 卡片，横向对齐。
pub fn field_grid(columns: i32) -> gtk::Grid {
    let grid = gtk::Grid::builder()
        .column_spacing(18)
        .row_spacing(6)
        .column_homogeneous(true)
        .build();
    grid.add_css_class("detail-grid");
    grid.set_margin_top(4);
    grid.set_margin_bottom(4);
    let _ = columns;
    grid
}

/// 网格单元：浅灰 key + 可选择 value；colspan 允许长字段跨列。
pub fn grid_cell(grid: &gtk::Grid, key: &str, value: &str, column: i32, row: i32, colspan: i32) {
    let cell = gtk::Box::new(gtk::Orientation::Vertical, 1);
    let key_label = gtk::Label::new(Some(&i18n::text(key)));
    key_label.set_xalign(0.0);
    key_label.add_css_class("field-name");
    let value_label = gtk::Label::new(Some(value));
    value_label.set_xalign(0.0);
    value_label.set_wrap(true);
    value_label.set_selectable(true);
    value_label.add_css_class("field-value");
    cell.append(&key_label);
    cell.append(&value_label);
    grid.attach(&cell, column, row, colspan.max(1), 1);
}
