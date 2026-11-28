//! CPU 温度聚合图（v5.4）：CPU 均温 + CPU 最高 + min/max 背景带 + GPU。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{GpuInfo, SensorKind, SensorReading};

use super::multi_chart::{ChartColor, MultiChart};

const CPU_COLOR: ChartColor = (0.302, 0.671, 0.969);
const CPU_MAX_COLOR: ChartColor = (0.969, 0.769, 0.302);
const GPU_COLOR: ChartColor = (0.608, 0.349, 0.714);

pub struct ChartPanel {
    chart: MultiChart,
    avg_label: gtk::Label,
    max_label: gtk::Label,
    gpu_label: Option<gtk::Label>,
    cpu_names: Vec<String>,
    gpu_index: Option<usize>,
}

/// 构建 CPU 温度聚合图；没有 CPU 温度传感器时返回 None。
pub fn build(
    container: &gtk::Box,
    sensors: &[SensorReading],
    gpu: Option<&GpuInfo>,
) -> Option<ChartPanel> {
    let cpu_names: Vec<String> = sensors
        .iter()
        .filter(|sensor| sensor.kind == SensorKind::Temperature && is_cpu_core(sensor))
        .map(|sensor| sensor.name.clone())
        .collect();
    if cpu_names.is_empty() {
        return None;
    }
    let values = cpu_values(sensors, &cpu_names);
    let (avg, max) = aggregate(&values);
    let gpu_temp = gpu.and_then(|gpu| gpu.temp_c);
    let mut specs = vec![
        (tr("CPU 均温", "CPU avg").to_owned(), CPU_COLOR),
        (tr("CPU 最高", "CPU max").to_owned(), CPU_MAX_COLOR),
    ];
    let mut initial = vec![avg, max];
    let gpu_index = gpu_temp.map(|temp| {
        specs.push((tr("GPU", "GPU").to_owned(), GPU_COLOR));
        initial.push(f64::from(temp));
        2
    });
    let chart = MultiChart::with_band(&specs, &initial, 60, Some(CPU_COLOR), CPU_COLOR);
    chart.push_band(
        values.iter().copied().fold(f64::MAX, f64::min),
        values.iter().copied().fold(f64::MIN, f64::max),
    );

    let card = gtk::Box::new(gtk::Orientation::Vertical, 8);
    card.add_css_class("card");
    let heading = gtk::Label::new(Some(tr(
        "CPU 平均 / 最高温度 · 最近 60 秒",
        "CPU avg / max temperature · last 60s",
    )));
    heading.set_xalign(0.0);
    heading.add_css_class("metric-title");
    card.append(&heading);
    card.append(&chart.widget());

    let legend = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    let avg_label = legend_label(
        CPU_COLOR,
        &format!("{} {avg:.1}°C", tr("CPU 均温", "CPU avg")),
    );
    let max_label = legend_label(
        CPU_MAX_COLOR,
        &format!("{} {max:.1}°C", tr("CPU 最高", "CPU max")),
    );
    legend.append(&avg_label);
    legend.append(&max_label);
    let gpu_label = gpu_temp.map(|temp| {
        let label = legend_label(GPU_COLOR, &format!("GPU {temp:.1}°C"));
        legend.append(&label);
        label
    });
    card.append(&legend);
    container.append(&card);

    Some(ChartPanel {
        chart,
        avg_label,
        max_label,
        gpu_label,
        cpu_names,
        gpu_index,
    })
}

impl ChartPanel {
    pub fn update(&self, sensors: &[SensorReading], gpu: Option<&GpuInfo>) {
        let values = cpu_values(sensors, &self.cpu_names);
        if values.is_empty() {
            return;
        }
        let (avg, max) = aggregate(&values);
        self.chart.push(0, avg);
        self.chart.push(1, max);
        self.chart.push_band(
            values.iter().copied().fold(f64::MAX, f64::min),
            values.iter().copied().fold(f64::MIN, f64::max),
        );
        self.avg_label.set_markup(&format!(
            "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> {} {avg:.1}°C",
            (CPU_COLOR.0 * 255.0) as u8,
            (CPU_COLOR.1 * 255.0) as u8,
            (CPU_COLOR.2 * 255.0) as u8,
            tr("CPU 均温", "CPU avg")
        ));
        self.max_label.set_markup(&format!(
            "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> {} {max:.1}°C",
            (CPU_MAX_COLOR.0 * 255.0) as u8,
            (CPU_MAX_COLOR.1 * 255.0) as u8,
            (CPU_MAX_COLOR.2 * 255.0) as u8,
            tr("CPU 最高", "CPU max")
        ));
        if let (Some(index), Some(label)) = (self.gpu_index, &self.gpu_label) {
            if let Some(temp) = gpu.and_then(|gpu| gpu.temp_c) {
                self.chart.push(index, f64::from(temp));
                label.set_markup(&format!(
                    "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> GPU {temp:.1}°C",
                    (GPU_COLOR.0 * 255.0) as u8,
                    (GPU_COLOR.1 * 255.0) as u8,
                    (GPU_COLOR.2 * 255.0) as u8
                ));
            }
        }
    }
}

fn legend_label(color: ChartColor, text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_markup(&format!(
        "<span foreground=\"#{:02x}{:02x}{:02x}\">●</span> {text}",
        (color.0 * 255.0) as u8,
        (color.1 * 255.0) as u8,
        (color.2 * 255.0) as u8
    ));
    label.add_css_class("subtitle");
    label
}

fn cpu_values(sensors: &[SensorReading], names: &[String]) -> Vec<f64> {
    names
        .iter()
        .filter_map(|name| {
            sensors
                .iter()
                .find(|sensor| sensor.name == *name)
                .map(|sensor| sensor.value)
        })
        .collect()
}

fn aggregate(values: &[f64]) -> (f64, f64) {
    let avg = values.iter().sum::<f64>() / values.len() as f64;
    let max = values.iter().copied().fold(f64::MIN, f64::max);
    (avg, max)
}

fn is_cpu_core(sensor: &SensorReading) -> bool {
    sensor.name.starts_with("dev.cpu.") && sensor.name.ends_with(".temperature")
}
