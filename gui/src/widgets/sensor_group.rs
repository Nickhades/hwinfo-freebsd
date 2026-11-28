//! CPU 核心温度聚合的可折叠 Expander。

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{SensorKind, SensorReading};

use super::sensor_group_math::aggregate_core_temps;

pub struct CpuGroup {
    expander: gtk::Expander,
    summary: gtk::Label,
    outlier_labels: RefCell<Vec<gtk::Label>>,
    outliers_box: gtk::Box,
    expansion: Rc<Cell<bool>>,
    expected_cores: usize,
}

pub fn build(
    container: &gtk::Box,
    sensors: &[SensorReading],
    expansion: Rc<Cell<bool>>,
    expected_cores: usize,
) -> CpuGroup {
    let expander = gtk::Expander::new(None);
    expander.set_expanded(expansion.get());
    let body = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let summary = gtk::Label::new(None);
    summary.set_xalign(0.0);
    summary.set_wrap(true);
    summary.add_css_class("subtitle");
    let outliers_box = gtk::Box::new(gtk::Orientation::Vertical, 1);
    let mut outlier_labels = Vec::new();
    for _ in 0..4 {
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_wrap(true);
        label.add_css_class("warn");
        label.set_visible(false);
        outliers_box.append(&label);
        outlier_labels.push(label);
    }
    body.append(&summary);
    body.append(&outliers_box);
    expander.set_child(Some(&body));
    let expansion_for_toggle = expansion.clone();
    expander.connect_expanded_notify(move |expander| {
        expansion_for_toggle.set(expander.is_expanded());
    });
    container.append(&expander);

    let group = CpuGroup {
        expander,
        summary,
        outlier_labels: RefCell::new(outlier_labels),
        outliers_box,
        expansion,
        expected_cores,
    };
    group.update(sensors);
    group
}

impl CpuGroup {
    pub fn update(&self, sensors: &[SensorReading]) {
        let cores = core_temps(sensors);
        let agg = aggregate_core_temps(&cores);
        if cores.is_empty() {
            self.expander.set_label(Some(&format!(
                "{} ({}) · --°C",
                tr("CPU 核心组", "CPU cores"),
                self.expected_cores.max(1)
            )));
            self.summary
                .set_text(tr("等待首帧温度…", "waiting for first sample…"));
            self.outliers_box.set_visible(false);
            return;
        }
        self.expander.set_label(Some(&format!(
            "{} ({}) · {:.1}°C",
            tr("CPU 核心组", "CPU cores"),
            cores.len(),
            agg.avg
        )));
        if agg.is_uniform {
            self.summary.set_text(&format!(
                "Core 0-{} {} {:.1}°C",
                cores.len().saturating_sub(1),
                tr("全部", "all"),
                agg.avg
            ));
        } else if agg.outliers.is_empty() {
            self.summary.set_text(&format!(
                "{} {:.1}°C ({}: {:.1}~{:.1}°C) · {}",
                tr("平均", "avg"),
                agg.avg,
                tr("区间", "range"),
                agg.min,
                agg.max,
                tr("核心间温差较大", "cores spread widely")
            ));
        } else {
            self.summary.set_text(&format!(
                "{} {:.1}°C · {} {:.1}°C · {} {:.1}°C",
                tr("平均", "avg"),
                agg.avg,
                tr("最高", "max"),
                agg.max,
                tr("最低", "min"),
                agg.min
            ));
        }
        self.outliers_box.set_visible(!agg.outliers.is_empty());
        let labels = self.outlier_labels.borrow();
        for (index, label) in labels.iter().enumerate() {
            if let Some((core, temp)) = agg.outliers.get(index) {
                label.set_text(&format!("⚠ Core {core}  {temp:.1}°C"));
                label.set_visible(true);
            } else {
                label.set_visible(false);
            }
        }
        let _ = &self.expansion;
    }
}

fn core_temps(sensors: &[SensorReading]) -> Vec<(usize, f32)> {
    sensors
        .iter()
        .filter(|sensor| {
            sensor.kind == SensorKind::Temperature
                && sensor.name.starts_with("dev.cpu.")
                && sensor.name.ends_with(".temperature")
        })
        .filter_map(|sensor| {
            let core = sensor
                .name
                .strip_prefix("dev.cpu.")
                .and_then(|rest| rest.strip_suffix(".temperature"))
                .and_then(|core| core.parse().ok())?;
            Some((core, sensor.value as f32))
        })
        .collect()
}
