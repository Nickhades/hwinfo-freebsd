//! 设备详情：基础属性 + PCI 配置空间 + NVMe SMART（按实际采到的数据展示）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::HardwareModel;

use super::detail_common::{format_bytes, line, opt, section, title, warn};
use super::detail_cpu;
use super::detail_usb;
use super::smart_bar::smart_bar;

/// 渲染设备详情；`index` 为 `model.devices` 的下标。
pub fn render(container: &gtk::Box, model: &HardwareModel, index: usize) {
    let Some(device) = model.devices.get(index) else {
        container.append(&title("设备不存在"));
        return;
    };
    let crumbs = crate::window::tree_model::breadcrumb(model, index);
    if crumbs.len() > 1 {
        let breadcrumb = gtk::Label::new(Some(&crumbs.join("  >  ")));
        breadcrumb.set_xalign(0.0);
        breadcrumb.set_wrap(true);
        breadcrumb.add_css_class("breadcrumb");
        container.append(&breadcrumb);
    }
    container.append(&title(device.name.as_deref().unwrap_or("(未命名设备)")));
    container.append(&line("分类", device.class.as_str()));
    container.append(&line("驱动", opt(&device.driver)));
    container.append(&line("描述", opt(&device.desc)));
    container.append(&line("位置", opt(&device.location)));
    container.append(&line("深度", device.depth.as_str()));
    if let Some(code) = device.pci_class_code {
        container.append(&line("PCI 类代码", &format!("0x{code:06x}")));
    }
    let children = model
        .devices
        .iter()
        .filter(|other| other.parent == Some(index as u32))
        .count();
    if children > 0 {
        container.append(&line("子设备", &format!("{children} 个（直接挂载）")));
        let descendants = descendants(model, index);
        container.append(&line(
            "子树设备",
            &format!("{descendants} 个（含所有层级）"),
        ));
    }

    if let Some(note) = &device.depth_note {
        warn(container, note);
    }
    if device.class == core_rs::model::DeviceClass::Cpu {
        if let Some(cpu) = &model.cpu {
            detail_cpu::render(container, cpu);
        }
    }
    if let Some(pci) = &device.pci {
        render_pci(container, pci);
    } else if device.class == core_rs::model::DeviceClass::Pci {
        container.append(&section("PCI 配置空间"));
        container.append(&line("状态", "点击后按需加载；需要 root"));
    }

    if let Some(nvme) = &device.nvme {
        render_nvme(container, nvme);
    }
    if let Some(usb) = &device.usb {
        detail_usb::descriptor(container, usb);
    }
}

/// PCI 配置空间（ID / 类名 / BDF / PCIe 链路 / BAR）。
fn render_pci(container: &gtk::Box, pci: &core_rs::model::PciInfo) {
    container.append(&section("PCI 配置空间"));
    container.append(&line(
        "ID",
        &format!(
            "{:04x}:{:04x} rev {:02x}",
            pci.vendor_id, pci.device_id, pci.revision
        ),
    ));
    container.append(&line(
        "类名",
        &format!("{} (0x{:06x})", pci.class_name, pci.class_code),
    ));
    container.append(&line(
        "BDF",
        &format!("{}:{}.{}", pci.bus, pci.slot, pci.func),
    ));
    if let Some(link) = pci.link {
        let row = line(
            "PCIe 链路",
            &format!("{} · x{}", link.generation(), link.width),
        );
        row.set_tooltip_text(Some(&pcie_bandwidth_hint(link.generation(), link.width)));
        container.append(&row);
    }
    for (bar_index, bar) in pci.bars.iter().enumerate() {
        let kind = if bar.is_io {
            "io"
        } else if bar.is_mem64 {
            "mem64"
        } else {
            "mem32"
        };
        container.append(&line(
            &format!("BAR{bar_index}"),
            &format!(
                "0x{:x} ({kind}{})",
                bar.base,
                if bar.prefetchable { ",pref" } else { "" }
            ),
        ));
    }
}

/// NVMe 控制器 + SMART 健康页。
fn render_nvme(container: &gtk::Box, nvme: &core_rs::model::NvmeDevice) {
    container.append(&section("NVMe SMART"));
    container.append(&line(
        "型号",
        &format!(
            "{} · FW {}",
            nvme.controller.model, nvme.controller.firmware
        ),
    ));
    container.append(&line(
        "容量",
        &format!(
            "{} · {}B sector",
            format_bytes(nvme.controller.namespace_size),
            nvme.controller.sector_size
        ),
    ));
    container.append(&line(
        "温度",
        &format!(
            "{:.2} °C ({} K)",
            nvme.smart.temperature_celsius, nvme.smart.temperature_kelvin
        ),
    ));
    container.append(&line("磨损", &format!("{}%", nvme.smart.percentage_used)));
    container.append(&smart_bar(
        f64::from(nvme.smart.percentage_used) / 100.0,
        &format!("已用寿命 {}%", nvme.smart.percentage_used),
    ));
    container.append(&line(
        "可用备用",
        &format!(
            "{}% (阈值 {}%)",
            nvme.smart.available_spare, nvme.smart.available_spare_threshold
        ),
    ));
    container.append(&smart_bar(
        f64::from(nvme.smart.available_spare) / 100.0,
        "可用备用",
    ));
    container.append(&line(
        "告警",
        if nvme.smart.critical_warning.any() {
            "存在 critical_warning"
        } else {
            "正常 (0x00)"
        },
    ));
    container.append(&line(
        "累计读写",
        &format!(
            "{} units read / {} units written",
            nvme.smart.data_units_read, nvme.smart.data_units_written
        ),
    ));
    container.append(&line(
        "通电",
        &format!(
            "{} 小时 · 不安全关机 {}",
            nvme.smart.power_on_hours, nvme.smart.unsafe_shutdowns
        ),
    ));
}

/// PCIe 链路 Tooltip：按代际/通道估算理论单向带宽。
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
    format!(
        "PCIe {generation} x{width}：{gt} GT/s/通道，理论单向约 {bandwidth:.2} GB/s（含编码开销）"
    )
}

fn descendants(model: &HardwareModel, index: usize) -> usize {
    let mut total = 0usize;
    let mut stack = vec![index];
    let mut seen = std::collections::HashSet::new();
    while let Some(parent) = stack.pop() {
        for (child_index, device) in model.devices.iter().enumerate() {
            if device.parent == Some(parent as u32) && seen.insert(child_index) {
                total += 1;
                stack.push(child_index);
            }
        }
    }
    total
}
