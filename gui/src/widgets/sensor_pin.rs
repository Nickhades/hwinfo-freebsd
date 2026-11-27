//! 传感器行图钉按钮：只更新共享 pinned 集合，不直接操作概览页。

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

pub fn button(sensor_name: &str, pinned: &Rc<RefCell<HashSet<String>>>) -> gtk::ToggleButton {
    let button = gtk::ToggleButton::new();
    button.add_css_class("pin-button");
    button.set_tooltip_text(Some("固定到概览自定义监控"));
    if let Some(texture) = crate::icon::texture("pin") {
        let image = gtk::Image::from_paintable(Some(&texture));
        image.set_pixel_size(12);
        button.set_child(Some(&image));
    } else {
        button.set_label("+");
    }
    button.set_active(pinned.borrow().contains(sensor_name));
    let name = sensor_name.to_owned();
    let pinned = pinned.clone();
    button.connect_toggled(move |button| {
        let mut set = pinned.borrow_mut();
        if button.is_active() {
            set.insert(name.clone());
        } else {
            set.remove(&name);
        }
    });
    button
}
