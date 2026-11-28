//! 多序列 60s 折线图：把 16 个 CPU 核心温度叠在一张图里（v2.5）。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo::{Context, LineCap, LineJoin, LinearGradient};

use super::multi_chart_hover;
use gtk::prelude::*;
use gtk4 as gtk;

pub type ChartColor = (f64, f64, f64);
type Band = Rc<RefCell<VecDeque<(f64, f64)>>>;

pub(crate) struct Series {
    pub(crate) color: ChartColor,
    pub(crate) points: VecDeque<f64>,
}

pub struct MultiChart {
    area: gtk::DrawingArea,
    series: Rc<RefCell<Vec<Series>>>,
    capacity: usize,
    band: Option<Band>,
}

impl MultiChart {
    /// 带 min/max 背景面积带的构造器（CPU 核心温度聚合）。
    pub fn with_band(
        specs: &[(String, ChartColor)],
        initial: &[f64],
        capacity: usize,
        band_color: Option<ChartColor>,
        default_color: ChartColor,
    ) -> Self {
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
            .map(|(index, (_name, color))| Series {
                color: *color,
                points: VecDeque::from(vec![initial.get(index).copied().unwrap_or(0.0)]),
            })
            .collect();
        let series = Rc::new(RefCell::new(series));
        let hovered: Rc<RefCell<Option<usize>>> = Rc::new(RefCell::new(None));
        let labels: Rc<Vec<String>> = Rc::new(specs.iter().map(|(name, _)| name.clone()).collect());
        multi_chart_hover::attach(&area, hovered.clone(), labels, series.clone());
        let draw_series = series.clone();
        let draw_hovered = hovered.clone();
        let band = band_color.map(|_| Rc::new(RefCell::new(VecDeque::new())));
        let draw_band = band.clone();
        let color = band_color.unwrap_or(default_color);
        area.set_draw_func(move |_area, cr, w, h| {
            draw(
                cr,
                w,
                h,
                &draw_series.borrow(),
                draw_band.as_ref().map(|band| band.borrow()),
                color,
                draw_hovered.borrow().as_ref().copied(),
            );
        });
        Self {
            area,
            series,
            capacity: capacity.max(2),
            band,
        }
    }

    /// 数值条：min/max 温度包络（比 16 条重复曲线更直观）。
    pub fn push_band(&self, min: f64, max: f64) {
        if let Some(band) = &self.band {
            let mut band = band.borrow_mut();
            if band.len() >= self.capacity {
                band.pop_front();
            }
            band.push_back((min, max));
            self.area.queue_draw();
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

fn draw(
    cr: &Context,
    width: i32,
    height: i32,
    series: &[Series],
    band: Option<std::cell::Ref<'_, VecDeque<(f64, f64)>>>,
    band_color: ChartColor,
    hovered: Option<usize>,
) {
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

    // 动态范围：过去 60 秒所有序列的最小/最大，再上下留 5°C padding。
    let mut raw_min = data
        .iter()
        .flat_map(|series| series.points.iter().copied())
        .fold(f64::INFINITY, f64::min);
    let mut raw_max = data
        .iter()
        .flat_map(|series| series.points.iter().copied())
        .fold(f64::NEG_INFINITY, f64::max);
    if let Some(band) = &band {
        raw_min = band.iter().map(|(low, _)| *low).fold(raw_min, f64::min);
        raw_max = band.iter().map(|(_, high)| *high).fold(raw_max, f64::max);
    }
    let min = raw_min - 5.0;
    let max = raw_max + 5.0;
    let span = (max - min).max(5.0);

    // 三条水平参考线 + 右侧刻度（跟随动态范围）。
    cr.set_line_width(1.0);
    for step in 0..=3 {
        let ratio = step as f64 / 3.0;
        let y = h - pad - ratio * (h - pad * 2.0);
        cr.set_source_rgba(0.55, 0.58, 0.63, 0.18);
        cr.move_to(pad, y);
        cr.line_to(w - pad, y);
        let _ = cr.stroke();
        cr.set_source_rgba(0.45, 0.49, 0.55, 0.75);
        cr.set_font_size(9.0);
        cr.move_to(w - 44.0, y + 3.0);
        let _ = cr.show_text(&format!("{:.0}°C", min + ratio * span));
    }

    let x_of =
        |index: usize, len: usize| pad + index as f64 * (w - pad * 2.0) / (len - 1).max(1) as f64;
    let y_of = |value: f64| h - pad - ((value - min) / span) * (h - pad * 2.0);

    // CPU min/max 背景带：不画 16 条重复曲线，只保留统计包络。
    if let Some(band) = &band {
        if band.len() >= 2 {
            let count = band.len();
            cr.move_to(x_of(0, count), y_of(band[0].1));
            for (index, (_, high)) in band.iter().enumerate() {
                cr.line_to(x_of(index, count), y_of(*high));
            }
            for (index, (low, _)) in band.iter().enumerate().rev() {
                cr.line_to(x_of(index, count), y_of(*low));
            }
            cr.close_path();
            cr.set_source_rgba(band_color.0, band_color.1, band_color.2, 0.16);
            let _ = cr.fill();
        }
    }

    // 以每列最高温度画一条“包络”渐变填充，避免多条填充互相遮盖。
    let max_len = data
        .iter()
        .map(|series| series.points.len())
        .max()
        .unwrap_or(0);
    if max_len >= 2 {
        cr.move_to(x_of(0, max_len), h - pad);
        for index in 0..max_len {
            if let Some(value) = data
                .iter()
                .filter_map(|series| series.points.get(index).copied())
                .reduce(f64::max)
            {
                cr.line_to(x_of(index, max_len), y_of(value));
            }
        }
        cr.line_to(x_of(max_len - 1, max_len), h - pad);
        cr.close_path();
        let gradient = LinearGradient::new(0.0, pad, 0.0, h - pad);
        gradient.add_color_stop_rgba(0.0, 0.302, 0.671, 0.969, 0.16);
        gradient.add_color_stop_rgba(1.0, 0.302, 0.671, 0.969, 0.0);
        cr.set_source(&gradient).ok();
        let _ = cr.fill();
    }

    // 16 条曲线本体：round join/cap，避免折点出现尖角。
    for series in &data {
        let count = series.points.len();
        if count == 0 {
            continue;
        }
        cr.set_source_rgb(series.color.0, series.color.1, series.color.2);
        cr.set_line_width(1.5);
        cr.set_line_cap(LineCap::Round);
        cr.set_line_join(LineJoin::Round);
        for (index, value) in series.points.iter().enumerate() {
            let x = x_of(index, count);
            let y = y_of(*value);
            if index == 0 {
                cr.move_to(x, y);
            } else {
                cr.line_to(x, y);
            }
        }
        let _ = cr.stroke();
    }

    // 悬浮十字准星：竖线 + 每个序列当前点。
    if let Some(index) = hovered {
        if max_len >= 2 && index < max_len {
            let x = x_of(index, max_len);
            cr.set_source_rgba(0.55, 0.58, 0.63, 0.55);
            cr.set_line_width(1.0);
            cr.move_to(x, pad);
            cr.line_to(x, h - pad);
            let _ = cr.stroke();
            for item in &data {
                if let Some(value) = item.points.get(index) {
                    cr.set_source_rgb(item.color.0, item.color.1, item.color.2);
                    cr.arc(x, y_of(*value), 2.5, 0.0, std::f64::consts::TAU);
                    let _ = cr.fill();
                }
            }
        }
    }
}
