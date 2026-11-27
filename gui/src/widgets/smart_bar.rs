//! SMART 百分比条（NVMe 磨损 / 备用空间）。

use gtk::prelude::*;
use gtk4 as gtk;

pub fn smart_bar(fraction: f64, text: &str) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let bar = gtk::ProgressBar::new();
    bar.set_fraction(fraction.clamp(0.0, 1.0));
    bar.set_hexpand(true);
    bar.set_valign(gtk::Align::Center);
    let label = gtk::Label::new(Some(text));
    label.add_css_class("subtitle");
    row.append(&bar);
    row.append(&label);
    row
}
