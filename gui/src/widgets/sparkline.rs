//! 实时小折线图：`DrawingArea` + cairo 绘制最近 N 个采样点。
//!
//! 温度曲线颜色跟随当前读数（绿/黄/红），下方使用同色半透明渐变填充；
//! 非温度传感器使用主题 accent 色。数据由主窗口 1s 定时器通过 `push()` 入队。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo::{Context, LineCap, LinearGradient};
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::SensorKind;

type Rgba = (f64, f64, f64, f64);

/// 一个小折线图控件；内部共享环形缓冲，`widget()` 可重复 append。
pub struct Sparkline {
    area: gtk::DrawingArea,
    history: Rc<RefCell<VecDeque<f64>>>,
    capacity: usize,
}

impl Sparkline {
    pub fn new(width: i32, height: i32, capacity: usize, initial: f64, kind: SensorKind) -> Self {
        let area = gtk::DrawingArea::builder()
            .content_width(width)
            .content_height(height)
            .build();
        area.add_css_class("sparkline");
        let history = Rc::new(RefCell::new(VecDeque::from(vec![initial])));
        let draw_history = history.clone();
        area.set_draw_func(move |area, cr, w, h| {
            let history = draw_history.borrow();
            draw(area, cr, w, h, &history, kind);
        });
        Self {
            area,
            history,
            capacity: capacity.max(2),
        }
    }

    /// 入队一个采样并重绘（容量满时丢弃最旧点）。
    pub fn push(&self, value: f64) {
        let mut history = self.history.borrow_mut();
        if history.len() >= self.capacity {
            history.pop_front();
        }
        history.push_back(value);
        drop(history);
        self.area.queue_draw();
    }

    pub fn widget(&self) -> gtk::Widget {
        self.area.clone().upcast()
    }
}

fn is_dark() -> bool {
    gtk::Settings::default()
        .map(|settings| settings.is_gtk_application_prefer_dark_theme())
        .unwrap_or(false)
}

fn accent_color() -> Rgba {
    if is_dark() {
        (0.388, 0.702, 0.929, 1.0) // #63b3ed
    } else {
        (0.169, 0.424, 0.690, 1.0) // #2b6cb0
    }
}

fn border_color() -> Rgba {
    if is_dark() {
        (0.35, 0.38, 0.42, 0.7)
    } else {
        (0.62, 0.66, 0.72, 0.5)
    }
}

/// 返回（RGBA, 语义色名）。温度按 `<60 绿 / 60–80 黄 / >80 红`；
/// 其它传感器使用 accent。
fn curve_color(kind: SensorKind, last: f64) -> (Rgba, &'static str) {
    if kind != SensorKind::Temperature {
        return (accent_color(), "accent");
    }
    if last < 60.0 {
        ((0.216, 0.694, 0.353, 1.0), "good") // 亮绿
    } else if last < 80.0 {
        ((0.902, 0.588, 0.078, 1.0), "warn") // 橙黄
    } else {
        ((0.878, 0.267, 0.267, 1.0), "bad") // 红
    }
}

fn draw(
    area: &gtk::DrawingArea,
    cr: &Context,
    width: i32,
    height: i32,
    history: &VecDeque<f64>,
    kind: SensorKind,
) {
    let _ = area;
    let dim = border_color();
    let w = width as f64;
    let h = height as f64;
    let pad = 2.0;

    cr.set_line_width(1.0);
    cr.set_source_rgba(dim.0, dim.1, dim.2, dim.3);
    cr.move_to(pad, h - pad);
    cr.line_to(w - pad, h - pad);
    let _ = cr.stroke();

    let points: Vec<f64> = history.iter().copied().filter(|v| v.is_finite()).collect();
    let last = points.last().copied().unwrap_or(0.0);
    let (color, _) = curve_color(kind, last);
    if points.len() < 2 {
        if !points.is_empty() {
            let x = w / 2.0;
            let y = h / 2.0;
            cr.set_source_rgba(color.0, color.1, color.2, color.3);
            cr.arc(x, y, 2.0, 0.0, std::f64::consts::TAU);
            let _ = cr.fill();
        }
        return;
    }
    let min = points.iter().copied().fold(f64::INFINITY, f64::min);
    let max = points.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(0.5);
    let step = (w - pad * 2.0) / (points.len() - 1).max(1) as f64;
    let y_of = |value: f64| {
        let ratio = (value - min) / span;
        (h - pad) - ratio * (h - pad * 2.0)
    };

    // 渐变填充（曲线顶部不透明 → 底部透明），营造“心电图”呼吸感。
    for (index, value) in points.iter().enumerate() {
        let x = pad + index as f64 * step;
        let y = y_of(*value);
        if index == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    cr.line_to(pad + (points.len() - 1) as f64 * step, h - pad);
    cr.line_to(pad, h - pad);
    cr.close_path();
    let gradient = LinearGradient::new(0.0, pad, 0.0, h);
    gradient.add_color_stop_rgba(0.0, color.0, color.1, color.2, 0.32);
    gradient.add_color_stop_rgba(1.0, color.0, color.1, color.2, 0.0);
    cr.set_source(&gradient).ok();
    let _ = cr.fill();

    // 曲线本体（更亮、更粗，白底/暗底下都醒目）。
    for (index, value) in points.iter().enumerate() {
        let x = pad + index as f64 * step;
        let y = y_of(*value);
        if index == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    cr.set_source_rgba(color.0, color.1, color.2, 1.0);
    cr.set_line_width(2.0);
    cr.set_line_cap(LineCap::Round);
    let _ = cr.stroke();
}
