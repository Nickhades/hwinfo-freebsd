//! USB 设备详情（VID/PID、总线地址、类型、速率与描述符字符串）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::{HardwareModel, UsbDevice};

use super::detail_common::{line, opt, section, title};

/// 渲染 USB 设备详情；`index` 为 `model.usb_devices` 的下标。
pub fn render(container: &gtk::Box, model: &HardwareModel, index: usize) {
    let Some(usb) = model.usb_devices.get(index) else {
        container.append(&title("USB 设备不存在"));
        return;
    };
    container.append(&title(&usb.display_name()));
    descriptor(container, usb);
}

/// 给 devinfo USB 节点复用：只输出描述符字段（调用方负责标题）。
pub fn descriptor(container: &gtk::Box, usb: &UsbDevice) {
    container.append(&section("USB 描述符"));
    container.append(&line("VID:PID", &usb.vendor_product()));
    container.append(&line(
        "总线/地址",
        &format!("bus {} · addr {}（端口由内核分配）", usb.bus, usb.address),
    ));
    container.append(&line(
        "类型",
        &format!(
            "{:02x}/{:02x}/{:02x}{}",
            usb.class_code,
            usb.subclass,
            usb.protocol,
            if usb.is_hub() { " (hub)" } else { "" }
        ),
    ));
    container.append(&line("速率", usb.speed_name()));
    container.append(&line("厂商", opt(&usb.manufacturer)));
    container.append(&line("产品", opt(&usb.product)));
    container.append(&line("序列号", opt(&usb.serial)));
    container.append(&line("说明", "描述符读取需要 root；非 root 时列表为空"));
}
