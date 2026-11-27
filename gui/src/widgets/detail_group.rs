//! 合成分组行详情：USB 设备组 / 存储磁盘组（总线树根节点）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::HardwareModel;

use super::detail_common::{clear, line, muted, section, title};

pub fn usb(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    container.append(&title("USB 设备（libusb）"));
    container.append(&line("设备数", &format!("{}", model.usb_devices.len())));
    let text = "这是 libusb 枚举结果，与 devinfo 设备树分开；展开左侧行查看每个 USB 设备，\
                点选后可看 VID/PID、总线地址、速率与描述符字符串。";
    let hint = gtk::Label::new(Some(text));
    hint.set_wrap(true);
    hint.set_xalign(0.0);
    hint.add_css_class("subtitle");
    container.append(&hint);
    container.append(&section("设备列表"));
    for usb in &model.usb_devices {
        container.append(&line(
            &usb.vendor_product(),
            &format!(
                "{} · bus {} addr {} · {}",
                usb.display_name(),
                usb.bus,
                usb.address,
                usb.speed_name()
            ),
        ));
    }
}

pub fn storage(container: &gtk::Box, model: &HardwareModel) {
    clear(container);
    container.append(&title("存储磁盘"));
    container.append(&line("磁盘数", &format!("{}", model.storage.len())));
    if model.storage.is_empty() {
        muted(container, "未发现磁盘");
        return;
    }
    let hint = gtk::Label::new(Some("展开左侧行查看每块磁盘、GEOM 分区与 SMART 健康详情。"));
    hint.set_wrap(true);
    hint.set_xalign(0.0);
    hint.add_css_class("subtitle");
    container.append(&hint);
    container.append(&section("磁盘列表"));
    for disk in &model.storage {
        container.append(&line(
            &disk.name,
            &format!(
                "{} · {} · {} 分区",
                disk.size_bytes.unwrap_or(0),
                disk.driver.as_deref().unwrap_or("-"),
                disk.partitions.len()
            ),
        ));
    }
}
