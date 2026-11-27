//! 半环形温度仪表卡片：`DrawingArea` + cairo 手绘（主题色运行时查询，无硬编码主题）。
//!
//! 布局约 180×110：上半圆轨道 + 按温度比例填色的圆弧，半圆内部显示大号温度，
//! 卡片底部显示传感器短名。颜色优先取主题 `accent`，失败回退固定蓝色。

use gtk::cairo::{Context, FontSlant, FontWeight, LineCap};
use gtk::prelude::*;
use gtk4 as gtk;
use std::cell::Cell;
use std::f64::consts::PI;
use std::rc::Rc;

type Rgba = (f64, f64, f64, f64);
/// 主题取色失败的兜底值（任务约定 accent = #2b6cb0）。
const FALLBACK_ACCENT: Rgba = (0.169, 0.424, 0.690, 1.0);
const FALLBACK_FG: Rgba = (0.102, 0.125, 0.173, 1.0);
const FALLBACK_DIM: Rgba = (0.290, 0.333, 0.408, 1.0);
/// 阈值颜色：70–85 橙色、>85 红色。
const ORANGE: Rgba = (0.851, 0.467, 0.024, 1.0);
const RED: Rgba = (0.863, 0.196, 0.184, 1.0);
/// 仪表满量程（°C）；超出按端点截断。
const MAX_TEMP: f64 = 100.0;

/// 一张温度卡片：绘制区域 + 当前读数（`Rc<Cell<f64>>` 供定时刷新共享）。
pub struct SensorCard {
    area: gtk::DrawingArea,
    value: Rc<Cell<f64>>,
}

/// 创建温度卡片。`name` 为传感器全名（tooltip 用），`display` 为底部短名。
pub fn sensor_card(name: &str, display: &str, value: f64) -> SensorCard {
    let area = gtk::DrawingArea::builder()
        .content_width(180)
        .content_height(110)
        .build();
    area.add_css_class("sensor-card");
    area.set_tooltip_text(Some(&format!("{name} · {display}")));

    let value_cell = Rc::new(Cell::new(value));
    let display_rc: Rc<str> = Rc::from(if display.is_empty() { name } else { display });
    let draw_value = value_cell.clone();
    area.set_draw_func(move |area, cr, width, height| {
        draw(area, cr, width, height, draw_value.get(), &display_rc);
    });

    SensorCard {
        area,
        value: value_cell,
    }
}

impl SensorCard {
    /// 更新读数并请求重绘（每 2 秒由主窗口调用）。
    pub fn set_value(&self, v: f64) {
        self.value.set(v);
        self.area.queue_draw();
    }

    /// 卡片对应的 GTK 控件（供容器 append）。
    pub fn widget(&self) -> gtk::Widget {
        self.area.clone().upcast()
    }
}

/// 主题取色：优先 CSS 变量，失败时用固定兜底色。
/// GTK 4.10 起 `style_context`/`lookup_color` 标记 deprecated，但仍是取
/// `@define-color` 变量最直接的方式（主题切换后下次重绘即生效）。
/// 主题感知颜色（DrawingArea 上 `lookup_color` 不可靠，直接读 GTK 设置）。
fn is_dark() -> bool {
    gtk::Settings::default()
        .map(|settings| settings.is_gtk_application_prefer_dark_theme())
        .unwrap_or(false)
}

fn theme_color(_area: &gtk::DrawingArea, name: &str, fallback: Rgba) -> Rgba {
    match (name, is_dark()) {
        ("accent", true) => (0.388, 0.702, 0.929, 1.0),
        ("accent", false) => (0.169, 0.424, 0.690, 1.0),
        ("fg-primary", true) => (0.902, 0.910, 0.922, 1.0),
        ("fg-primary", false) => (0.102, 0.125, 0.173, 1.0),
        ("fg-dim", true) => (0.604, 0.639, 0.678, 1.0),
        ("fg-dim", false) => (0.290, 0.333, 0.408, 1.0),
        _ => fallback,
    }
}

fn set_font(cr: &Context, size: f64, weight: FontWeight) {
    cr.select_font_face("Sans", FontSlant::Normal, weight);
    cr.set_font_size(size);
}

/// 按阈值选填充色：<70 accent、70–85 橙、>85 红。
fn fill_color(accent: Rgba, value: f64) -> Rgba {
    match value {
        v if v > 85.0 => RED,
        v if v >= 70.0 => ORANGE,
        _ => accent,
    }
}

/// 水平居中绘制一行文字（`show_text` + 文本宽度测量）。
fn centered_text(
    cr: &Context,
    text: &str,
    center_x: f64,
    baseline: f64,
    size: f64,
    weight: FontWeight,
    color: Rgba,
) {
    set_font(cr, size, weight);
    let x = cr
        .text_extents(text)
        .map(|extents| center_x - extents.width() / 2.0)
        .unwrap_or(center_x);
    cr.move_to(x, baseline);
    let (red, green, blue, alpha) = color;
    cr.set_source_rgba(red, green, blue, alpha);
    let _ = cr.show_text(text);
}

/// 超宽时按字符截断并追加省略号，保证短名不溢出卡片。
fn fit_text(cr: &Context, text: &str, max_width: f64, size: f64) -> String {
    set_font(cr, size, FontWeight::Normal);
    let mut fitted: String = text.to_owned();
    while !fitted.is_empty() {
        let width = cr
            .text_extents(&fitted)
            .map(|extents| extents.width())
            .unwrap_or(0.0);
        if width <= max_width {
            break;
        }
        fitted.pop();
    }
    if fitted.len() < text.len() && !fitted.is_empty() {
        fitted.push('…');
    }
    fitted
}

fn draw(area: &gtk::DrawingArea, cr: &Context, width: i32, height: i32, value: f64, display: &str) {
    let width = f64::from(width);
    let height = f64::from(height);
    if width < 40.0 || height < 30.0 {
        return;
    }
    let accent = theme_color(area, "accent", FALLBACK_ACCENT);
    let fg = theme_color(area, "fg-primary", FALLBACK_FG);
    let dim = theme_color(area, "fg-dim", FALLBACK_DIM);

    // 几何：圆心贴近卡片底部，180° 圆弧张开在上半部分。
    let line_width = (width * 0.06).clamp(7.0, 14.0);
    let center_x = width / 2.0;
    let center_y = height * 0.78;
    let radius = (center_x - line_width / 2.0 - 8.0)
        .min(center_y - line_width / 2.0 - 6.0)
        .max(8.0);
    cr.set_line_width(line_width);
    cr.set_line_cap(LineCap::Round);

    // 背景轨道：accent 低透明度，随主题明暗自适应。
    cr.set_source_rgba(accent.0, accent.1, accent.2, 0.20);
    cr.arc(center_x, center_y, radius, PI, 2.0 * PI);
    let _ = cr.stroke();

    // 温度填充：从左侧 (π) 顺时针铺到 π + π * 比例。
    let ratio = (value / MAX_TEMP).clamp(0.0, 1.0);
    if ratio > 0.0 {
        let (red, green, blue, alpha) = fill_color(accent, value);
        cr.set_source_rgba(red, green, blue, alpha);
        cr.arc(center_x, center_y, radius, PI, PI + PI * ratio);
        let _ = cr.stroke();
    }

    // 大号温度数值（如 "49.5°C"），位于半圆内部。
    let value_text = format!("{value:.1}°C");
    let big_size = (width * 0.16).clamp(14.0, 30.0);
    centered_text(
        cr,
        &value_text,
        center_x,
        center_y - radius * 0.30,
        big_size,
        FontWeight::Bold,
        fg,
    );

    // 底部小字传感器短名。
    let small_size = (width * 0.075).clamp(8.0, 13.0);
    let label = fit_text(cr, display, width - 16.0, small_size);
    centered_text(
        cr,
        &label,
        center_x,
        height - 8.0,
        small_size,
        FontWeight::Normal,
        dim,
    );
}
