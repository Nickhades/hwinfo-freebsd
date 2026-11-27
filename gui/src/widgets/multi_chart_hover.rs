//! 60s 图表十字准星 + Tooltip：悬浮时显示该时间点所有序列值。

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use super::multi_chart::Series;

pub fn attach(
    area: &gtk::DrawingArea,
    hovered: Rc<RefCell<Option<usize>>>,
    labels: Rc<Vec<String>>,
    series: Rc<RefCell<Vec<Series>>>,
) {
    let area_for_motion = area.clone();
    let hovered_for_motion = hovered.clone();
    let series_for_motion = series.clone();
    let labels_for_motion = labels.clone();
    let motion = gtk::EventControllerMotion::new();
    motion.connect_motion(move |_, x, _| {
        let max_len = series_for_motion
            .borrow()
            .iter()
            .map(|item| item.points.len())
            .max()
            .unwrap_or(0);
        let width = f64::from(area_for_motion.width()).max(1.0);
        if max_len < 2 {
            return;
        }
        let pad = 8.0;
        let ratio = ((x - pad) / (width - pad * 2.0)).clamp(0.0, 1.0);
        let index = (ratio * (max_len - 1) as f64).round() as usize;
        *hovered_for_motion.borrow_mut() = Some(index);
        area_for_motion.queue_draw();

        let mut lines = Vec::new();
        for (position, item) in series_for_motion.borrow().iter().enumerate() {
            if let (Some(value), Some(label)) =
                (item.points.get(index), labels_for_motion.get(position))
            {
                lines.push(format!("{label}: {value:.1}°C"));
            }
        }
        let seconds = max_len.saturating_sub(1 + index);
        let text = if lines.is_empty() {
            format!("T-{seconds}s")
        } else {
            format!("T-{seconds}s\n{}", lines.join("\n"))
        };
        area_for_motion.set_tooltip_text(Some(&text));
    });
    let area_for_leave = area.clone();
    let hovered_for_leave = hovered.clone();
    motion.connect_leave(move |_| {
        *hovered_for_leave.borrow_mut() = None;
        area_for_leave.set_tooltip_text(None);
        area_for_leave.queue_draw();
    });
    area.add_controller(motion);
}
