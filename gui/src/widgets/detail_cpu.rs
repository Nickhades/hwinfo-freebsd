//! CPUID 深度详情（v2.1）：代号/步进/微码/指令集/缓存，全部运行时探测。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::CpuInfo;

use super::detail_common::{field_grid, format_bytes, frame, grid_cell};

pub fn render(container: &gtk::Box, cpu: &CpuInfo) {
    let grid = field_grid(3);
    grid_cell(&grid, "厂商", &cpu.vendor, 0, 0, 1);
    grid_cell(&grid, "品牌", &cpu.brand, 1, 0, 2);
    grid_cell(
        &grid,
        "家族/型号/步进",
        &format!(
            "0x{:02x} / 0x{:02x} / {}",
            cpu.family, cpu.model, cpu.stepping
        ),
        0,
        1,
        1,
    );
    grid_cell(
        &grid,
        "微码 revision",
        &match cpu.microcode {
            Some(revision) => format!("{revision:#x}"),
            None => "需 root / cpuctl".to_owned(),
        },
        1,
        1,
        1,
    );
    if let (Some(base), Some(max)) = (cpu.base_mhz, cpu.max_mhz) {
        grid_cell(&grid, "频率", &format!("{base}–{max} MHz"), 2, 1, 1);
    }
    frame(container, "CPUID 深度", &grid);

    if !cpu.features.is_empty() {
        let features = gtk::Label::new(Some(&cpu.features.join(" · ")));
        features.set_xalign(0.0);
        features.set_wrap(true);
        features.set_selectable(true);
        features.add_css_class("field-value");
        frame(container, "指令集", &features);
    }

    if !cpu.caches.is_empty() {
        let cache_grid = field_grid(3);
        for (index, cache) in cpu.caches.iter().enumerate() {
            let kind = match cache.kind.as_str() {
                "Data" => "数据",
                "Instruction" => "指令",
                "Unified" => "统一",
                other => other,
            };
            grid_cell(
                &cache_grid,
                &format!("L{} {kind}", cache.level),
                &format!(
                    "{} · {} 路 · {}B line",
                    format_bytes(cache.size_bytes),
                    cache.ways,
                    cache.line_size
                ),
                (index % 3) as i32,
                (index / 3) as i32,
                1,
            );
        }
        frame(container, "缓存", &cache_grid);
    }
}
