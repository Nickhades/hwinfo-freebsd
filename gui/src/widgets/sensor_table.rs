//! HWiNFO 风格传感器表：CPU 核心温度自动聚合，名称/当前/最小/最大/平均 + 5px 进度条。

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{SensorKind, SensorReading};

use super::sensor_table_group::{average, entries, value_label, values_for};

use super::sensor_table_format::{
    apply_bar_status_value, apply_status_value, format_value_kind, fraction_value,
};

#[derive(Debug, Clone, Copy)]
struct Stats {
    min: f64,
    max: f64,
    sum: f64,
    count: u64,
}

struct Row {
    key: String,
    names: Vec<String>,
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
    for (column, text) in [
        tr("传感器", "Sensor"),
        tr("当前", "Current"),
        tr("最小", "Min"),
        tr("最大", "Max"),
        tr("平均", "Avg"),
        "",
        "",
    ]
    .iter()
    .enumerate()
    {
        let label = gtk::Label::new(Some(text));
        label.set_xalign(if column == 0 { 0.0 } else { 1.0 });
        label.add_css_class("sensor-table-header");
        grid.attach(&label, column as i32, 0, 1, 1);
    }

    let entries = entries(sensors);
    let mut rows = Vec::with_capacity(entries.len());
    let mut stats = HashMap::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let values = values_for(sensors, &entry.names);
        let current_value = average(&values);
        let key = entry.names.join("|");
        let row_index = index as i32 + 1;
        let name = gtk::Label::new(Some(&entry.display));
        name.set_xalign(0.0);
        name.set_hexpand(true);
        name.set_tooltip_text(Some(&entry.names.join(", ")));
        name.add_css_class("sensor-name");
        let current = value_label(format_value_kind(entry.kind, current_value), true);
        let min = value_label(format_value_kind(entry.kind, current_value), false);
        let max = value_label(format_value_kind(entry.kind, current_value), false);
        let avg = value_label(format_value_kind(entry.kind, current_value), false);
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(fraction_value(entry.kind, current_value));
        bar.set_size_request(90, 5);
        bar.add_css_class("sensor-progress");
        apply_bar_status_value(&bar, entry.kind, current_value);
        apply_status_value(&current, entry.kind, current_value);
        grid.attach(&name, 0, row_index, 1, 1);
        grid.attach(&current, 1, row_index, 1, 1);
        grid.attach(&min, 2, row_index, 1, 1);
        grid.attach(&max, 3, row_index, 1, 1);
        grid.attach(&avg, 4, row_index, 1, 1);
        grid.attach(&bar, 5, row_index, 1, 1);
        if entry.names.len() == 1 {
            grid.attach(
                &super::sensor_pin::button(&entry.names[0], &pinned),
                6,
                row_index,
                1,
                1,
            );
        }
        stats.insert(
            key.clone(),
            Stats {
                min: current_value,
                max: current_value,
                sum: current_value,
                count: 1,
            },
        );
        rows.push(Row {
            key,
            names: entry.names.clone(),
            kind: entry.kind,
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
            let values = values_for(sensors, &row.names);
            if values.is_empty() {
                continue;
            }
            let current_value = average(&values);
            let entry = stats.entry(row.key.clone()).or_insert(Stats {
                min: current_value,
                max: current_value,
                sum: current_value,
                count: 1,
            });
            entry.min = entry.min.min(current_value);
            entry.max = entry.max.max(current_value);
            entry.sum += current_value;
            entry.count += 1;
            row.current
                .set_text(&format_value_kind(row.kind, current_value));
            row.min.set_text(&format_value_kind(row.kind, entry.min));
            row.max.set_text(&format_value_kind(row.kind, entry.max));
            row.avg
                .set_text(&format_value_kind(row.kind, entry.sum / entry.count as f64));
            apply_status_value(&row.current, row.kind, current_value);
            row.bar
                .set_fraction(fraction_value(row.kind, current_value));
            apply_bar_status_value(&row.bar, row.kind, current_value);
        }
    }
}
