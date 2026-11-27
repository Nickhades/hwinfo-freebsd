//! 电池趋势：最近 5 分钟电量百分比折线（v3.5）。

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

use gtk::cairo::{Context, LineCap, LineJoin};
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::BatteryInfo;

const CAPACITY: usize = 300; // 1s × 5min

pub struct BatteryTrend {
    area: gtk::DrawingArea,
    points: Rc<RefCell<VecDeque<f64>>>,
    status: gtk::Label,
}

pub fn build(container: &gtk::Box, battery: &BatteryInfo) -> BatteryTrend {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.add_css_class("card");
    let heading = gtk::Label::new(Some("电池趋势 · 最近 5 分钟"));
    heading.set_xalign(0.0);
    heading.add_css_class("metric-title");
    card.append(&heading);

    let area = gtk::DrawingArea::builder()
        .height_request(90)
        .content_height(90)
        .hexpand(true)
        .build();
    area.add_css_class("battery-trend");
    let points: Rc<RefCell<VecDeque<f64>>> = Rc::new(RefCell::new(VecDeque::new()));
    let draw_points = points.clone();
    area.set_draw_func(move |_area, cr, w, h| {
        draw(cr, w, h, &draw_points.borrow());
    });
    card.append(&area);

    let status = gtk::Label::new(None);
    status.set_xalign(0.0);
    status.add_css_class("subtitle");
    card.append(&status);
    container.append(&card);

    let trend = BatteryTrend {
        area,
        points,
        status,
    };
    trend.update(battery);
    trend
}

impl BatteryTrend {
    pub fn update(&self, battery: &BatteryInfo) {
        if let Some(capacity) = battery.capacity_percent {
            let mut points = self.points.borrow_mut();
            if points.len() >= CAPACITY {
                points.pop_front();
            }
            points.push_back(f64::from(capacity));
            self.area.queue_draw();
        }
        let cycles = battery
            .cycle_count
            .map(|value| format!("{value} 次循环"))
            .unwrap_or_else(|| "循环次数未知".to_owned());
        let rate = battery
            .rate_mw
            .map(|value| format!("{} mW", value.abs()))
            .unwrap_or_else(|| "功耗未知".to_owned());
        self.status.set_text(&format!(
            "当前 {:.1}% · {cycles} · {rate} · {}",
            battery.capacity_percent.unwrap_or(0.0),
            if battery.charging {
                "充电中"
            } else {
                "放电中"
            }
        ));
    }
}

fn draw(cr: &Context, width: i32, height: i32, points: &VecDeque<f64>) {
    let w = f64::from(width);
    let h = f64::from(height);
    let pad = 8.0;
    cr.set_line_width(1.0);
    for value in [0.0, 25.0, 50.0, 75.0, 100.0] {
        let y = h - pad - (value / 100.0) * (h - pad * 2.0);
        cr.set_source_rgba(0.55, 0.58, 0.63, 0.16);
        cr.move_to(pad, y);
        cr.line_to(w - pad, y);
        let _ = cr.stroke();
    }
    if points.len() < 2 {
        return;
    }
    let last = points.len() - 1;
    cr.set_source_rgb(0.220, 0.851, 0.663);
    cr.set_line_width(2.0);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    for (index, value) in points.iter().enumerate() {
        let x = pad + index as f64 * (w - pad * 2.0) / last as f64;
        let y = h - pad - (*value / 100.0).clamp(0.0, 1.0) * (h - pad * 2.0);
        if index == 0 {
            cr.move_to(x, y);
        } else {
            cr.line_to(x, y);
        }
    }
    let _ = cr.stroke();
}
