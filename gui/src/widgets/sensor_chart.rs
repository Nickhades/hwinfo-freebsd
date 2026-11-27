//! CPU 核心温度大图 + 图例（v2.5）：多序列叠图，替换每核一行折线。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{GpuInfo, SensorKind, SensorReading};

use super::multi_chart::{ChartColor, MultiChart};

const GPU_COLOR: ChartColor = (0.608, 0.349, 0.714);

const PALETTE: [ChartColor; 16] = [
    (0.302, 0.671, 0.969),
    (0.694, 0.592, 0.988),
    (1.000, 0.663, 0.302),
    (0.220, 0.851, 0.663),
    (0.412, 0.859, 0.486),
    (0.976, 0.514, 0.514),
    (0.969, 0.769, 0.302),
    (0.427, 0.753, 0.973),
    (0.851, 0.596, 0.988),
    (0.973, 0.729, 0.494),
    (0.514, 0.949, 0.804),
    (0.749, 0.910, 0.514),
    (0.973, 0.596, 0.749),
    (0.678, 0.769, 0.973),
    (0.851, 0.812, 0.690),
    (0.690, 0.886, 0.886),
];

pub struct LegendItem {
    pub name: String,
    pub label: gtk::Label,
}

pub struct ChartPanel {
    chart: MultiChart,
    pub legend: Vec<LegendItem>,
    names: Vec<String>,
    gpu_index: Option<usize>,
    gpu_legend: Option<LegendItem>,
}

/// 构建 CPU 核心温度叠图；没有 CPU 温度传感器时返回 None。
pub fn build(
    container: &gtk::Box,
    sensors: &[SensorReading],
    gpu: Option<&GpuInfo>,
) -> Option<ChartPanel> {
    let mut selected: Vec<&SensorReading> = sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature && is_cpu_core(sensor))
        .collect();
    if selected.len() < 2 {
        return None;
    }
    selected.truncate(PALETTE.len());
    selected.sort_by_key(|a| core_sort_key(a));

    let gpu_temp = gpu.and_then(|gpu| gpu.temp_c);
    let mut specs: Vec<(String, ChartColor)> = selected
        .iter()
        .enumerate()
        .map(|(index, sensor)| (short_name(sensor), PALETTE[index]))
        .collect();
    let mut initial: Vec<f64> = selected.iter().map(|sensor| sensor.value).collect();
    let gpu_index = gpu_temp.map(|temp| {
        specs.push(("GPU".to_owned(), GPU_COLOR));
        initial.push(f64::from(temp));
        selected.len()
    });
    let chart = MultiChart::new(&specs, &initial, 60);

    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("card");
    let heading = gtk::Label::new(Some(if gpu_index.is_some() {
        "CPU 核心 + AMD GPU 温度 · 最近 60 秒"
    } else {
        "CPU 核心温度 · 最近 60 秒"
    }));
    heading.set_xalign(0.0);
    heading.add_css_class("metric-title");
    card.append(&heading);
    card.append(&chart.widget());

    let legend = gtk::FlowBox::builder()
        .max_children_per_line(8)
        .selection_mode(gtk::SelectionMode::None)
        .column_spacing(12)
        .row_spacing(4)
        .build();
    let mut items = Vec::with_capacity(selected.len());
    for (index, sensor) in selected.iter().enumerate() {
        let color = PALETTE[index % PALETTE.len()];
        let label = gtk::Label::new(None);
        label.set_markup(&format!(
            "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> {} {:.1}°C",
            (color.0 * 255.0) as u8,
            (color.1 * 255.0) as u8,
            (color.2 * 255.0) as u8,
            short_name(sensor),
            sensor.value
        ));
        label.add_css_class("subtitle");
        legend.insert(&label, -1);
        items.push(LegendItem {
            name: sensor.name.clone(),
            label,
        });
    }
    let mut gpu_legend = None;
    if let (Some(_index), Some(_gpu)) = (gpu_index, gpu) {
        let label = gtk::Label::new(None);
        label.set_markup(&format!(
            "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> AMD GPU {:.1}°C",
            (GPU_COLOR.0 * 255.0) as u8,
            (GPU_COLOR.1 * 255.0) as u8,
            (GPU_COLOR.2 * 255.0) as u8,
            gpu_temp.unwrap_or(0.0)
        ));
        label.add_css_class("subtitle");
        legend.insert(&label, -1);
        gpu_legend = Some(LegendItem {
            name: "gpu.amdgpu.temperature".to_owned(),
            label,
        });
    }
    card.append(&legend);
    container.append(&card);
    Some(ChartPanel {
        chart,
        legend: items,
        names: selected.iter().map(|sensor| sensor.name.clone()).collect(),
        gpu_index,
        gpu_legend,
    })
}

impl ChartPanel {
    pub fn update(&self, sensors: &[SensorReading], gpu: Option<&GpuInfo>) {
        if let (Some(index), Some(temp)) = (self.gpu_index, gpu.and_then(|gpu| gpu.temp_c)) {
            self.chart.push(index, f64::from(temp));
            if let Some(item) = &self.gpu_legend {
                item.label.set_markup(&format!(
                    "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> AMD GPU {temp:.1}°C",
                    (GPU_COLOR.0 * 255.0) as u8,
                    (GPU_COLOR.1 * 255.0) as u8,
                    (GPU_COLOR.2 * 255.0) as u8,
                ));
            }
        }
        for (index, name) in self.names.iter().enumerate() {
            if let Some(sensor) = sensors.iter().find(|sensor| sensor.name == *name) {
                self.chart.push(index, sensor.value);
                if let Some(item) = self.legend.iter().find(|item| item.name == *name) {
                    let color = PALETTE[index % PALETTE.len()];
                    item.label.set_markup(&format!(
                        "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> {} {:.1}°C",
                        (color.0 * 255.0) as u8,
                        (color.1 * 255.0) as u8,
                        (color.2 * 255.0) as u8,
                        short_name_from_name(name),
                        sensor.value
                    ));
                }
            }
        }
    }
}

fn is_cpu_core(sensor: &SensorReading) -> bool {
    sensor.name.starts_with("dev.cpu.") && sensor.name.ends_with(".temperature")
}

fn core_sort_key(sensor: &SensorReading) -> u32 {
    sensor
        .name
        .strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
        .and_then(|core| core.parse().ok())
        .unwrap_or(u32::MAX)
}

fn short_name(sensor: &SensorReading) -> String {
    sensor
        .name
        .strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
        .map(|core| format!("Core{core}"))
        .or_else(|| sensor.label.clone())
        .unwrap_or_else(|| sensor.name.clone())
}

fn short_name_from_name(name: &str) -> String {
    name.strip_prefix("dev.cpu.")
        .and_then(|rest| rest.strip_suffix(".temperature"))
        .map(|core| format!("Core{core}"))
        .unwrap_or_else(|| name.to_owned())
}
