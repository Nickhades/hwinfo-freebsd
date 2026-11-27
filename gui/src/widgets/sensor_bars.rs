//! 风扇转速 / CPU 频率长条（v2.5）；没有对应传感器时不伪造数据。

use std::cell::Cell;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{SensorKind, SensorReading};

use super::detail_common::muted;

pub struct BarRow {
    pub name: String,
    pub kind: SensorKind,
    pub value: gtk::Label,
    pub bar: gtk::ProgressBar,
    max_seen: Cell<f64>,
}

pub fn build(container: &gtk::Box, sensors: &[SensorReading]) -> Vec<BarRow> {
    let selected: Vec<&SensorReading> = sensors
        .iter()
        .filter(|sensor| matches!(sensor.kind, SensorKind::Fan | SensorKind::Frequency))
        .collect();
    if selected.is_empty() {
        muted(
            container,
            "本机未检测到风扇转速或 CPU 频率传感器（驱动可能未暴露）",
        );
        return Vec::new();
    }

    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("card");
    let mut rows = Vec::with_capacity(selected.len());
    for sensor in selected {
        let line = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        let name = gtk::Label::new(Some(&sensor_label(sensor)));
        name.set_xalign(0.0);
        name.set_width_chars(18);
        name.add_css_class("sensor-name");
        let value = gtk::Label::new(Some(&format_value(sensor)));
        value.set_xalign(1.0);
        value.set_width_chars(10);
        value.add_css_class("sensor-value");
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(1.0);
        bar.set_hexpand(true);
        bar.set_valign(gtk::Align::Center);
        bar.set_tooltip_text(Some("相对于本传感器观测峰值的比例；标签为绝对值"));
        if sensor.kind == SensorKind::Fan {
            bar.add_css_class("bar-fan");
        } else {
            bar.add_css_class("bar-freq");
        }
        line.append(&name);
        line.append(&value);
        line.append(&bar);
        card.append(&line);
        rows.push(BarRow {
            name: sensor.name.clone(),
            kind: sensor.kind,
            value,
            bar,
            max_seen: Cell::new(sensor.value.max(1.0)),
        });
    }
    container.append(&card);
    rows
}

pub fn update(rows: &[BarRow], sensors: &[SensorReading]) {
    for row in rows {
        let Some(sensor) = sensors.iter().find(|sensor| sensor.name == row.name) else {
            continue;
        };
        row.value.set_text(&format_value(sensor));
        let max = row.max_seen.get().max(sensor.value).max(1.0);
        row.max_seen.set(max);
        let fraction = (sensor.value / max).clamp(0.0, 1.0);
        row.bar.set_fraction(fraction);
        let prefix = if row.kind == SensorKind::Fan {
            "风扇"
        } else {
            "频率"
        };
        row.bar.set_tooltip_text(Some(&format!(
            "{prefix} {}：{:.0}（观测峰值 {:.0}，比例 {:.0}%）",
            row.name,
            sensor.value,
            max,
            fraction * 100.0
        )));
    }
}

fn sensor_label(sensor: &SensorReading) -> String {
    if sensor.kind == SensorKind::Frequency && sensor.name.starts_with("dev.cpu.") {
        return "CPU 频率".to_owned();
    }
    sensor.label.clone().unwrap_or_else(|| sensor.name.clone())
}

fn format_value(sensor: &SensorReading) -> String {
    match sensor.kind {
        SensorKind::Fan => format!("{:.0} RPM", sensor.value),
        SensorKind::Frequency => format!("{:.0} MHz", sensor.value),
        _ => format!("{:.2}", sensor.value),
    }
}
