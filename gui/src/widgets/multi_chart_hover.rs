//! 60s 图表十字准星 + Tooltip：悬浮时显示当前值与近 30s 峰值/谷值。
//!
//! 暂停刷新时主定时器停止，series 本身就是冻结快照；游标只读它。

use std::cell::RefCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use std::collections::VecDeque;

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

        let series_ref = series_for_motion.borrow();
        let mut lines = Vec::new();
        for (position, item) in series_ref.iter().enumerate() {
            if let (Some(value), Some(label)) =
                (item.points.get(index), labels_for_motion.get(position))
            {
                lines.push(format!("{label}: {value:.1}°C"));
            }
        }
        // 以 CPU 均温（第一条序列）计算游标附近近 30s 的峰值/谷值。
        if let Some(cpu_avg) = series_ref.first() {
            if let Some((peak, valley)) = peak_valley_in_window(&cpu_avg.points, index, 30) {
                lines.push(format!("近30s 峰值 {peak:.1}°C · 谷值 {valley:.1}°C"));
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

/// 游标前后 `window` 个采样内的峰值/谷值；用于暂停后回溯。
fn peak_valley_in_window(
    points: &VecDeque<f64>,
    cursor: usize,
    window: usize,
) -> Option<(f64, f64)> {
    if points.is_empty() || window == 0 {
        return None;
    }
    let start = cursor.saturating_sub(window.saturating_sub(1));
    let mut peak = f64::MIN;
    let mut valley = f64::MAX;
    for index in start..=cursor.min(points.len().saturating_sub(1)) {
        if let Some(value) = points.get(index) {
            peak = peak.max(*value);
            valley = valley.min(*value);
        }
    }
    if peak == f64::MIN {
        None
    } else {
        Some((peak, valley))
    }
}

#[cfg(test)]
mod tests {
    use super::peak_valley_in_window;
    use std::collections::VecDeque;

    #[test]
    fn window_reports_peak_and_valley() {
        let points = VecDeque::from(vec![40.0, 42.0, 48.0, 43.0, 41.0]);
        let (peak, valley) = peak_valley_in_window(&points, 3, 4).unwrap();
        assert_eq!(peak, 48.0);
        assert_eq!(valley, 40.0);
    }

    #[test]
    fn empty_series_has_no_range() {
        assert!(peak_valley_in_window(&VecDeque::new(), 0, 30).is_none());
    }
}
