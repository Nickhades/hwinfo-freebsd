//! 多序列 60s 折线图：把 16 个 CPU 核心温度叠在一张图里（v2.5）。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo::{Context, LineCap};
use gtk::prelude::*;
use gtk4 as gtk;

pub type ChartColor = (f64, f64, f64);

struct Series {
    name: String,
    color: ChartColor,
    points: VecDeque<f64>,
}

pub struct MultiChart {
    area: gtk::DrawingArea,
    series: Rc<RefCell<Vec<Series>>>,
    capacity: usize,
}

impl MultiChart {
    pub fn new(specs: &[(String, ChartColor)], initial: &[f64], capacity: usize) -> Self {
        let area = gtk::DrawingArea::builder()
            .width_request(900)
            .height_request(180)
            .content_height(180)
            .hexpand(true)
            .vexpand(false)
            .build();
        area.add_css_class("multi-chart");
        let series: Vec<Series> = specs
            .iter()
            .enumerate()
            .map(|(index, (name, color))| Series {
                name: name.clone(),
                color: *color,
                points: VecDeque::from(vec![initial.get(index).copied().unwrap_or(0.0)]),
            })
            .collect();
        let series = Rc::new(RefCell::new(series));
        let draw_series = series.clone();
        area.set_draw_func(move |_area, cr, w, h| {
            draw(cr, w, h, &draw_series.borrow());
        });
        Self {
            area,
            series,
            capacity: capacity.max(2),
        }
    }

    pub fn push(&self, index: usize, value: f64) {
        if let Some(series) = self.series.borrow_mut().get_mut(index) {
            if series.points.len() >= self.capacity {
                series.points.pop_front();
            }
            series.points.push_back(value);
            self.area.queue_draw();
        }
    }

    pub fn widget(&self) -> gtk::Widget {
        self.area.clone().upcast()
    }
}

fn draw(cr: &Context, width: i32, height: i32, series: &[Series]) {
    let w = f64::from(width);
    let h = f64::from(height);
    let pad = 8.0;
    let data: Vec<&Series> = series
        .iter()
        .filter(|series| !series.points.is_empty())
        .collect();
    if data.is_empty() {
        return;
    }
    let min = data
        .iter()
        .flat_map(|series| series.points.iter().copied())
        .fold(f64::INFINITY, f64::min);
    let max = data
        .iter()
        .flat_map(|series| series.points.iter().copied())
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (max - min).max(5.0);

    // 三条水平参考线 + 右侧刻度（不引入任何固定温度阈值）。
    cr.set_line_width(1.0);
    for step in 0..=2 {
        let ratio = step as f64 / 2.0;
        let y = h - pad - ratio * (h - pad * 2.0);
        cr.set_source_rgba(0.55, 0.58, 0.63, 0.18);
        cr.move_to(pad, y);
        cr.line_to(w - pad, y);
        let _ = cr.stroke();
        cr.set_source_rgba(0.45, 0.49, 0.55, 0.75);
        cr.set_font_size(9.0);
        cr.move_to(w - 3.0, y + 3.0);
        let _ = cr.show_text(&format!("{:.0}", min + ratio * span));
    }

    for series in &data {
        let count = series.points.len();
        if count == 0 {
            continue;
        }
        let step = (w - pad * 2.0) / (count - 1).max(1) as f64;
        cr.set_source_rgb(series.color.0, series.color.1, series.color.2);
        cr.set_line_width(1.5);
        cr.set_line_cap(LineCap::Round);
        for (index, value) in series.points.iter().enumerate() {
            let x = pad + index as f64 * step;
            let ratio = (value - min) / span;
            let y = h - pad - ratio * (h - pad * 2.0);
            if index == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        let _ = cr.stroke();
    }
    let _ = data.first().map(|series| &series.name);
}
