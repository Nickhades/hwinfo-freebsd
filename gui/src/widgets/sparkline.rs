//! 实时小折线图：`DrawingArea` + cairo 绘制最近 N 个采样点。
//!
//! 用于传感器页面（最近 60 秒温度/转速波动）。数据由主窗口 1s 定时器
//! 通过 `push()` 入队；绘制自动按 min/max 缩放，无数据时画基线。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo::{Context, LineCap};
use gtk::prelude::*;
use gtk4 as gtk;

type Rgba = (f64, f64, f64, f64);

/// 一个小折线图控件；内部共享环形缓冲，`widget()` 可重复 append。
pub struct Sparkline {
    area: gtk::DrawingArea,
    history: Rc<RefCell<VecDeque<f64>>>,
    capacity: usize,
}

impl Sparkline {
    pub fn new(width: i32, height: i32, capacity: usize, initial: f64) -> Self {
        let area = gtk::DrawingArea::builder()
            .content_width(width)
            .content_height(height)
            .build();
        area.add_css_class("sparkline");
        let history = Rc::new(RefCell::new(VecDeque::from(vec![initial])));
        let draw_history = history.clone();
        area.set_draw_func(move |area, cr, w, h| {
            let history = draw_history.borrow();
            draw(area, cr, w, h, &history);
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

/// 主题感知的颜色：GTK 4 的 `lookup_color` 在 DrawingArea 上不可靠，
/// 直接读 `gtk-application-prefer-dark-theme`（主题切换后下一次重绘即生效）。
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

fn draw(area: &gtk::DrawingArea, cr: &Context, width: i32, height: i32, history: &VecDeque<f64>) {
    let _ = area;
    let accent = accent_color();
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
    if points.len() < 2 {
        if !points.is_empty() {
            let x = w / 2.0;
            let y = h / 2.0;
            cr.set_source_rgba(accent.0, accent.1, accent.2, accent.3);
            cr.arc(x, y, 1.8, 0.0, std::f64::consts::TAU);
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

    cr.set_source_rgba(accent.0, accent.1, accent.2, 1.0);
    cr.set_line_width(1.6);
    cr.set_line_cap(LineCap::Round);
    for (index, value) in points.iter().enumerate() {
        let x = pad + index as f64 * step;
        let y = y_of(*value);
        if index == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    let _ = cr.stroke();

    // 填充曲线下方区域，提高可读性。
    cr.line_to(pad + (points.len() - 1) as f64 * step, h - pad);
    cr.line_to(pad, h - pad);
    cr.close_path();
    cr.set_source_rgba(accent.0, accent.1, accent.2, 0.12);
    let _ = cr.fill();
}
