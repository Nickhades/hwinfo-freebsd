//! 设备详情深层区块：PCI 配置空间 / NVMe SMART（从 detail_device 拆出）。

use gtk::prelude::*;
use gtk4 as gtk;

use super::detail_common::{field_grid, format_bytes, grid_cell, section};
use super::smart_bar::smart_bar;

/// PCI 配置空间（ID / 类名 / BDF / PCIe 链路 / BAR）。
pub fn render_pci(container: &gtk::Box, pci: &core_rs::model::PciInfo) {
    container.append(&section("PCI 配置空间"));
    let grid = field_grid(2);
    grid_cell(
        &grid,
        "ID",
        &format!(
            "{:04x}:{:04x} rev {:02x}",
            pci.vendor_id, pci.device_id, pci.revision
        ),
        0,
        0,
        1,
    );
    grid_cell(
        &grid,
        "类名",
        &format!("{} (0x{:06x})", pci.class_name, pci.class_code),
        1,
        0,
        1,
    );
    grid_cell(
        &grid,
        "BDF",
        &format!("{}:{}.{}", pci.bus, pci.slot, pci.func),
        0,
        1,
        1,
    );
    if let Some(link) = pci.link {
        let text = format!("{} · x{}", link.generation(), link.width);
        grid_cell(&grid, "PCIe 链路", &text, 1, 1, 1);
        let _ = pcie_bandwidth_hint(link.generation(), link.width);
    }
    for (index, bar) in pci.bars.iter().enumerate() {
        let kind = if bar.is_io {
            "io"
        } else if bar.is_mem64 {
            "mem64"
        } else {
            "mem32"
        };
        grid_cell(
            &grid,
            &format!("BAR{index}"),
            &format!(
                "0x{:x} ({kind}{})",
                bar.base,
                if bar.prefetchable { ",pref" } else { "" }
            ),
            (index % 2) as i32,
            2 + (index / 2) as i32,
            1,
        );
    }
    container.append(&grid);
}

/// NVMe 控制器 + SMART 健康页。
pub fn render_nvme(container: &gtk::Box, nvme: &core_rs::model::NvmeDevice) {
    container.append(&section("NVMe SMART"));
    let grid = field_grid(2);
    grid_cell(
        &grid,
        "型号 / 固件",
        &format!("{} · {}", nvme.controller.model, nvme.controller.firmware),
        0,
        0,
        2,
    );
    grid_cell(
        &grid,
        "容量",
        &format!(
            "{} · {}B sector",
            format_bytes(nvme.controller.namespace_size),
            nvme.controller.sector_size
        ),
        0,
        1,
        1,
    );
    grid_cell(
        &grid,
        "温度",
        &format!(
            "{:.2} °C ({} K)",
            nvme.smart.temperature_celsius, nvme.smart.temperature_kelvin
        ),
        1,
        1,
        1,
    );
    grid_cell(
        &grid,
        "磨损",
        &format!("{}%", nvme.smart.percentage_used),
        0,
        2,
        1,
    );
    grid_cell(
        &grid,
        "可用备用",
        &format!(
            "{}% (阈值 {}%)",
            nvme.smart.available_spare, nvme.smart.available_spare_threshold
        ),
        1,
        2,
        1,
    );
    grid_cell(
        &grid,
        "累计读写",
        &format!(
            "{} / {} units",
            nvme.smart.data_units_read, nvme.smart.data_units_written
        ),
        0,
        3,
        2,
    );
    grid_cell(
        &grid,
        "通电 / 不安全关机",
        &format!(
            "{} h / {}",
            nvme.smart.power_on_hours, nvme.smart.unsafe_shutdowns
        ),
        0,
        4,
        2,
    );
    container.append(&grid);
    container.append(&smart_bar(
        f64::from(nvme.smart.percentage_used) / 100.0,
        &format!("已用寿命 {}%", nvme.smart.percentage_used),
    ));
    container.append(&smart_bar(
        f64::from(nvme.smart.available_spare) / 100.0,
        "可用备用",
    ));
}

fn pcie_bandwidth_hint(generation: &str, width: u8) -> String {
    let gen_num = generation
        .trim_start_matches("Gen")
        .parse::<u8>()
        .unwrap_or(0);
    let gt = match gen_num {
        1 => 2.5,
        2 => 5.0,
        3 => 8.0,
        4 => 16.0,
        5 => 32.0,
        _ => 0.0,
    };
    if gt == 0.0 || width == 0 {
        return format!("PCIe {generation} x{width}（未知速率）");
    }
    let efficiency = if gen_num <= 2 { 0.8 } else { 128.0 / 130.0 };
    let bandwidth = gt * f64::from(width) * efficiency / 8.0;
    format!("PCIe {generation} x{width}：理论单向约 {bandwidth:.2} GB/s")
}
