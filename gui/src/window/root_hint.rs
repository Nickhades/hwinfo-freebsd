//! root 运行提示 Popover（从 status_bar 拆出，控制单文件行数）。

use gtk::prelude::*;
use gtk4 as gtk;

pub(super) fn show(parent: &gtk::Label) {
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
