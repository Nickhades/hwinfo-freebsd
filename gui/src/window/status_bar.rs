//! 底部状态栏：摘要文本、模式判断（全量 / 受限）与 root 提示 Popover。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::HardwareModel;

/// 构建状态栏（点击弹出“以 root 运行”提示，非模态 Popover）。
pub fn build() -> gtk::Label {
    let status = gtk::Label::new(Some("正在采集设备树…"));
    status.set_xalign(0.0);
    status.add_css_class("status-bar");
    let status_for_hint = status.clone();
    let gesture = gtk::GestureClick::new();
    gesture.connect_released(move |_, _, _, _| show_root_hint(&status_for_hint));
    status.add_controller(gesture);
    status
}

/// 状态栏摘要：模式前缀（全量 / 受限）+ 关键计数。
pub fn summary_text(model: &HardwareModel) -> String {
    let smbios_full = model
        .smbios
        .as_ref()
        .is_some_and(|smbios| smbios.full_parsed);
    let usb_ready = !model.usb_devices.is_empty();
    let mode = if smbios_full && usb_ready {
        "全量模式".to_owned()
    } else {
        // 缺失统计：SMBIOS 非全表 + USB 为空 + 带降级说明的设备数（最多计 3 台）。
        let mut missing = 0usize;
        if !smbios_full {
            missing += 1;
        }
        if !usb_ready {
            missing += 1;
        }
        missing += model
            .devices
            .iter()
            .filter(|device| device.depth_note.is_some())
            .count()
            .min(3);
        format!("受限模式（缺失 {missing} 项）")
    };
    let smbios = model
        .smbios
        .as_ref()
        .map(|smbios| {
            format!(
                "{} {}",
                smbios.system.manufacturer.as_deref().unwrap_or("-"),
                smbios.system.product.as_deref().unwrap_or("-")
            )
        })
        .unwrap_or_else(|| "SMBIOS 不可用".to_owned());
    let battery = model
        .battery
        .as_ref()
        .map(|battery| {
            let icon = if battery.charging { "⚡🔋" } else { "🔋" };
            format!(" · {icon}{:.0}%", battery.capacity_percent.unwrap_or(0.0))
        })
        .unwrap_or_default();
    format!(
        "{mode} · {} 设备 · {} 传感器 · {} 网络接口 · {} USB{battery} · {smbios}",
        model.len(),
        model.sensors.len(),
        model.networks.len(),
        model.usb_devices.len(),
    )
}

/// 点击状态栏时在状态栏上方弹出的 root 运行提示（非模态 Popover）。
fn show_root_hint(parent: &gtk::Label) {
    let popover = gtk::Popover::new();
    popover.set_parent(parent);
    popover.set_position(gtk::PositionType::Top);
    popover.set_has_arrow(true);
    let label = gtk::Label::new(Some(
        "以 root 运行可获得完整深度信息：\nsudo target/debug/hwinfo-gui",
    ));
    label.set_xalign(0.0);
    label.set_margin_top(10);
    label.set_margin_bottom(10);
    label.set_margin_start(12);
    label.set_margin_end(12);
    popover.set_child(Some(&label));
    popover.connect_closed(|popover| popover.unparent());
    popover.popup();
}
