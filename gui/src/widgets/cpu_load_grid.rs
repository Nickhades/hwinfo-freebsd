//! 逐核 CPU 负载网格：固定行，1s 只更新 label / ProgressBar，绝不重建 Grid。

use std::cell::RefCell;
use std::collections::HashMap;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{CpuLoad, HardwareModel};

#[derive(Debug, Clone, Copy)]
struct Stats {
    min: f32,
    max: f32,
    sum: f64,
    count: u64,
}

struct LoadRow {
    core_id: u32,
    value: gtk::Label,
    min: gtk::Label,
    max: gtk::Label,
    avg: gtk::Label,
    bar: gtk::ProgressBar,
}

pub struct CpuLoadGrid {
    rows: Vec<LoadRow>,
    stats: RefCell<HashMap<u32, Stats>>,
}

pub fn build(container: &gtk::Box, model: &HardwareModel) -> CpuLoadGrid {
    let count = model
        .cpu_loads
        .as_ref()
        .map(|load| load.cpu_count as usize)
        .filter(|count| *count > 0)
        .unwrap_or_else(|| model.count(core_rs::model::DeviceClass::Cpu));
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.add_css_class("card");
    let heading = gtk::Label::new(Some(tr(
        "CPU 负载 · 逐核（1s 差分）",
        "CPU load · per core (1s delta)",
    )));
    heading.set_xalign(0.0);
    heading.add_css_class("metric-title");
    card.append(&heading);
    if count == 0 {
        let label = gtk::Label::new(Some(tr("未检测到 CPU 核心", "no CPU cores detected")));
        label.add_css_class("muted");
        card.append(&label);
        container.append(&card);
        return CpuLoadGrid {
            rows: Vec::new(),
            stats: RefCell::new(HashMap::new()),
        };
    }

    let grid = gtk::Grid::builder()
        .column_spacing(10)
        .row_spacing(1)
        .build();
    for (column, text) in [
        tr("核心", "Core"),
        tr("负载", "Load"),
        tr("当前", "Current"),
        tr("最小", "Min"),
        tr("最大", "Max"),
        tr("平均", "Avg"),
    ]
    .iter()
    .enumerate()
    {
        let label = gtk::Label::new(Some(text));
        label.set_xalign(if column == 0 { 0.0 } else { 1.0 });
        label.add_css_class("sensor-table-header");
        grid.attach(&label, column as i32, 0, 1, 1);
    }

    let mut rows = Vec::with_capacity(count);
    for core_id in 0..count as u32 {
        let row = core_id as i32 + 1;
        let name = gtk::Label::new(Some(&format!("Core {core_id}")));
        name.set_xalign(0.0);
        name.set_width_chars(10);
        name.add_css_class("sensor-name");
        let bar = gtk::ProgressBar::new();
        bar.set_size_request(120, 5);
        bar.set_hexpand(true);
        bar.add_css_class("cpu-load-bar");
        let value = load_label("-", true);
        let min = load_label("-", false);
        let max = load_label("-", false);
        let avg = load_label("-", false);
        grid.attach(&name, 0, row, 1, 1);
        grid.attach(&bar, 1, row, 1, 1);
        grid.attach(&value, 2, row, 1, 1);
        grid.attach(&min, 3, row, 1, 1);
        grid.attach(&max, 4, row, 1, 1);
        grid.attach(&avg, 5, row, 1, 1);
        rows.push(LoadRow {
            core_id,
            value,
            min,
            max,
            avg,
            bar,
        });
    }
    card.append(&grid);
    container.append(&card);
    let table = CpuLoadGrid {
        rows,
        stats: RefCell::new(HashMap::new()),
    };
    if let Some(load) = &model.cpu_loads {
        table.update(load);
    }
    table
}

impl CpuLoadGrid {
    pub fn update(&self, load: &CpuLoad) {
        let mut stats = self.stats.borrow_mut();
        for row in &self.rows {
            let Some(core) = load.cores.iter().find(|core| core.core_id == row.core_id) else {
                continue;
            };
            let Some(value) = core.load_percent else {
                row.value.set_text("-");
                row.bar.set_fraction(0.0);
                clear_load_class(&row.bar);
                continue;
            };
            let entry = stats.entry(row.core_id).or_insert(Stats {
                min: value,
                max: value,
                sum: 0.0,
                count: 0,
            });
            entry.min = entry.min.min(value);
            entry.max = entry.max.max(value);
            entry.sum += f64::from(value);
            entry.count += 1;
            row.value.set_text(&format!("{value:.1}%"));
            row.min.set_text(&format!("{:.1}%", entry.min));
            row.max.set_text(&format!("{:.1}%", entry.max));
            row.avg
                .set_text(&format!("{:.1}%", entry.sum / entry.count as f64));
            row.bar.set_fraction(f64::from(value) / 100.0);
            set_load_class(&row.bar, value);
        }
    }
}

fn load_label(text: &str, current: bool) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(1.0);
    label.set_width_chars(6);
    if current {
        label.add_css_class("sensor-value");
    } else {
        label.add_css_class("subtitle");
    }
    label
}

fn clear_load_class(bar: &gtk::ProgressBar) {
    for class in ["load-low", "load-mid", "load-high"] {
        bar.remove_css_class(class);
    }
}

fn set_load_class(bar: &gtk::ProgressBar, value: f32) {
    clear_load_class(bar);
    bar.add_css_class(if value >= 90.0 {
        "load-high"
    } else if value >= 70.0 {
        "load-mid"
    } else {
        "load-low"
    });
}
