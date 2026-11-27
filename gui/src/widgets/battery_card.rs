//! 概览页电池健康卡（v3.5）。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::BatteryInfo;

pub fn build(battery: &BatteryInfo) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
    card.add_css_class("card");
    card.set_hexpand(true);

    let title = gtk::Label::new(Some(tr("电池健康", "Battery health")));
    title.set_xalign(0.0);
    title.add_css_class("metric-title");
    card.append(&title);

    let health = battery.health_percent.unwrap_or(0.0);
    let value = gtk::Label::new(Some(&format!("{health:.1}%")));
    value.set_xalign(0.0);
    value.add_css_class("metric-value");
    let status = if health < 60.0 {
        "bad"
    } else if health < 80.0 {
        "warn"
    } else {
        "good"
    };
    value.add_css_class(status);
    card.append(&value);

    let cycles = battery
        .cycle_count
        .map(|cycles| format!("{cycles} {}", tr("次循环", "cycles")))
        .unwrap_or_else(|| tr("循环次数未知", "cycles unknown").to_owned());
    let capacity = battery.capacity_percent.unwrap_or(0.0);
    let detail = gtk::Label::new(Some(&format!(
        "{cycles} · {} {capacity:.0}%{}",
        tr("电量", "charge"),
        if battery.charging {
            tr(" · 充电中", " · charging")
        } else {
            ""
        }
    )));
    detail.set_xalign(0.0);
    detail.set_wrap(true);
    detail.add_css_class("subtitle");
    card.append(&detail);

    if capacity < 20.0 && !battery.charging {
        let warning = gtk::Label::new(Some(tr("电量低，请连接电源", "Battery low, connect power")));
        warning.set_xalign(0.0);
        warning.add_css_class("warn");
        card.append(&warning);
    }
    if let Some(model) = &battery.model {
        let model_label = gtk::Label::new(Some(model));
        model_label.set_xalign(0.0);
        model_label.add_css_class("muted");
        card.append(&model_label);
    }
    card
}
