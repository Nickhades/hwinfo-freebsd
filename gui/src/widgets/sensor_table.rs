//! HWiNFO 风格传感器表：名称 / 当前 / 最小 / 最大 / 平均 / 极细进度条。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{SensorKind, SensorReading};

use super::sensor_table_format::{
    apply_bar_status, apply_status, format_value, format_value_kind, fraction, short_name,
};

#[derive(Debug, Clone, Copy)]
struct Stats {
    min: f64,
    max: f64,
    sum: f64,
    count: u64,
}

struct Row {
    name: String,
    kind: SensorKind,
    current: gtk::Label,
    min: gtk::Label,
    max: gtk::Label,
    avg: gtk::Label,
    bar: gtk::ProgressBar,
}

pub struct SensorTable {
    rows: Vec<Row>,
    stats: RefCell<HashMap<String, Stats>>,
}

pub fn build(
    container: &gtk::Box,
    sensors: &[SensorReading],
    pinned: Rc<RefCell<HashSet<String>>>,
) -> SensorTable {
    let grid = gtk::Grid::builder()
        .column_spacing(12)
        .row_spacing(2)
        .build();
    grid.add_css_class("sensor-table");
    grid.set_hexpand(true);
    let headers = [
        tr("传感器", "Sensor"),
        tr("当前", "Current"),
        tr("最小", "Min"),
        tr("最大", "Max"),
        tr("平均", "Avg"),
        "",
        "",
    ];
    for (column, text) in headers.iter().enumerate() {
        let label = gtk::Label::new(Some(text));
        label.set_xalign(if column == 0 { 0.0 } else { 1.0 });
        label.add_css_class("sensor-table-header");
        grid.attach(&label, column as i32, 0, 1, 1);
    }

    let mut rows = Vec::with_capacity(sensors.len());
    let mut stats = HashMap::with_capacity(sensors.len());
    for (index, sensor) in sensors.iter().enumerate() {
        let name = gtk::Label::new(Some(&short_name(sensor)));
        name.set_xalign(0.0);
        name.set_hexpand(true);
        name.set_tooltip_text(Some(&sensor.name));
        name.add_css_class("sensor-name");
        let current = value_label(format_value(sensor), true);
        let min = value_label(format_value(sensor), false);
        let max = value_label(format_value(sensor), false);
        let avg = value_label(format_value(sensor), false);
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(fraction(sensor));
        bar.set_size_request(90, 5);
        bar.add_css_class("sensor-progress");
        apply_bar_status(&bar, sensor);
        let row_index = index as i32 + 1;
        grid.attach(&name, 0, row_index, 1, 1);
        grid.attach(&current, 1, row_index, 1, 1);
        grid.attach(&min, 2, row_index, 1, 1);
        grid.attach(&max, 3, row_index, 1, 1);
        grid.attach(&avg, 4, row_index, 1, 1);
        grid.attach(&bar, 5, row_index, 1, 1);
        grid.attach(
            &super::sensor_pin::button(&sensor.name, &pinned),
            6,
            row_index,
            1,
            1,
        );
        stats.insert(
            sensor.name.clone(),
            Stats {
                min: sensor.value,
                max: sensor.value,
                sum: sensor.value,
                count: 1,
            },
        );
        rows.push(Row {
            name: sensor.name.clone(),
            kind: sensor.kind,
            current,
            min,
            max,
            avg,
            bar,
        });
    }
    container.append(&grid);
    SensorTable {
        rows,
        stats: RefCell::new(stats),
    }
}

impl SensorTable {
    pub fn update(&self, sensors: &[SensorReading]) {
        let mut stats = self.stats.borrow_mut();
        for row in &self.rows {
            let Some(sensor) = sensors.iter().find(|sensor| sensor.name == row.name) else {
                continue;
            };
            let entry = stats.entry(row.name.clone()).or_insert(Stats {
                min: sensor.value,
                max: sensor.value,
                sum: sensor.value,
                count: 1,
            });
            entry.min = entry.min.min(sensor.value);
            entry.max = entry.max.max(sensor.value);
            entry.sum += sensor.value;
            entry.count += 1;
            row.current.set_text(&format_value(sensor));
            row.min.set_text(&format_value_kind(row.kind, entry.min));
            row.max.set_text(&format_value_kind(row.kind, entry.max));
            row.avg
                .set_text(&format_value_kind(row.kind, entry.sum / entry.count as f64));
            apply_status(&row.current, sensor);
            row.bar.set_fraction(fraction(sensor));
            apply_bar_status(&row.bar, sensor);
        }
    }
}

fn value_label(text: String, current: bool) -> gtk::Label {
    let label = gtk::Label::new(Some(&text));
    label.set_xalign(1.0);
    label.set_width_chars(9);
    if current {
        label.add_css_class("sensor-value");
    } else {
        label.add_css_class("subtitle");
    }
    label
}
