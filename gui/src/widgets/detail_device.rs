//! 设备详情：基础属性 + PCI 配置空间 + NVMe SMART（按实际采到的数据展示）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::HardwareModel;

use super::detail_common::{field_grid, frame, grid_cell, line, opt, section, title, warn};
use super::detail_cpu;
use super::detail_device_deep;
use super::detail_usb;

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
    let grid = field_grid(3);
    grid_cell(&grid, "分类", device.class.as_str(), 0, 0, 1);
    grid_cell(&grid, "驱动", opt(&device.driver), 1, 0, 1);
    grid_cell(&grid, "深度", device.depth.as_str(), 2, 0, 1);
    grid_cell(&grid, "描述", opt(&device.desc), 0, 1, 2);
    grid_cell(&grid, "位置", opt(&device.location), 2, 1, 1);
    if let Some(code) = device.pci_class_code {
        grid_cell(&grid, "PCI 类代码", &format!("0x{code:06x}"), 0, 2, 1);
    }
    let children = model
        .devices
        .iter()
        .filter(|other| other.parent == Some(index as u32))
        .count();
    if children > 0 {
        grid_cell(&grid, "直接子设备", &format!("{children} 个"), 1, 2, 1);
        grid_cell(
            &grid,
            "子树设备",
            &format!("{} 个", descendants(model, index)),
            2,
            2,
            1,
        );
    }
    frame(container, "基本信息", &grid);

    if let Some(note) = &device.depth_note {
        warn(container, note);
    }
    if device.class == core_rs::model::DeviceClass::Cpu {
        if let Some(cpu) = &model.cpu {
            detail_cpu::render(container, cpu);
        }
    }
    if let Some(pci) = &device.pci {
        detail_device_deep::render_pci(container, pci);
    } else if device.class == core_rs::model::DeviceClass::Pci {
        container.append(&section("PCI 配置空间"));
        container.append(&line("状态", "点击后按需加载；需要 root"));
    }

    if let Some(nvme) = &device.nvme {
        detail_device_deep::render_nvme(container, nvme);
    }
    if let Some(usb) = &device.usb {
        detail_usb::descriptor(container, usb);
    }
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
