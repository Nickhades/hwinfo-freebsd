//! 设备/传感器组成环形图（概览页右下），用 cairo 直接绘制，无图表依赖。

use gtk::cairo::{Context, FontSlant, FontWeight};
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;
use core_rs::model::{DeviceClass, HardwareModel};

#[derive(Clone)]
struct Slice {
    name: &'static str,
    count: usize,
    color: &'static str,
    rgba: (f64, f64, f64),
}

pub fn card(model: &HardwareModel) -> gtk::Box {
    let slices = slices(model);
    let total: usize = slices.iter().map(|slice| slice.count).sum();
    let root = gtk::Box::new(gtk::Orientation::Vertical, 6);
    root.add_css_class("card");
    root.set_size_request(380, -1);
    root.set_valign(gtk::Align::Start);

    let title = gtk::Label::new(Some(tr("组成分布", "Composition")));
    title.set_xalign(0.0);
    title.add_css_class("metric-title");
    root.append(&title);

    if total == 0 {
        let label = gtk::Label::new(Some(tr("暂无设备/传感器数据", "No device/sensor data")));
        label.add_css_class("muted");
        root.append(&label);
        return root;
    }

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let area = gtk::DrawingArea::builder()
        .content_width(150)
        .content_height(150)
        .build();
    let draw_slices = slices.clone();
    area.set_draw_func(move |_area, cr, w, h| draw(cr, w, h, &draw_slices));
    row.append(&area);

    let legend = gtk::Box::new(gtk::Orientation::Vertical, 5);
    legend.set_valign(gtk::Align::Center);
    for slice in &slices {
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_markup(&format!(
            "<span foreground=\"{}\">●</span> {}  <b>{}</b>",
            slice.color, slice.name, slice.count
        ));
        label.add_css_class("field-value");
        legend.append(&label);
    }
    let total_label = gtk::Label::new(Some(&format!("{} {total}", tr("合计", "Total"))));
    total_label.set_xalign(0.0);
    total_label.add_css_class("subtitle");
    legend.append(&total_label);
    row.append(&legend);
    root.append(&row);
    root
}

fn slices(model: &HardwareModel) -> Vec<Slice> {
    vec![
        Slice {
            name: tr("CPU 节点", "CPU nodes"),
            count: model.count(DeviceClass::Cpu),
            color: "#4dabf7",
            rgba: (0.302, 0.671, 0.969),
        },
        Slice {
            name: tr("PCI 设备", "PCI devices"),
            count: model.count(DeviceClass::Pci),
            color: "#b197fc",
            rgba: (0.694, 0.592, 0.988),
        },
        Slice {
            name: tr("USB 设备", "USB devices"),
            count: model.count(DeviceClass::Usb),
            color: "#ffa94d",
            rgba: (1.0, 0.663, 0.302),
        },
        Slice {
            name: tr("网络接口", "Network interfaces"),
            count: model.networks.len(),
            color: "#38d9a9",
            rgba: (0.220, 0.851, 0.663),
        },
        Slice {
            name: tr("传感器", "Sensors"),
            count: model.sensors.len(),
            color: "#69db7c",
            rgba: (0.412, 0.859, 0.486),
        },
    ]
}

fn draw(cr: &Context, width: i32, height: i32, slices: &[Slice]) {
    let total: usize = slices.iter().map(|slice| slice.count).sum();
    if total == 0 {
        return;
    }
    let center_x = f64::from(width) / 2.0;
    let center_y = f64::from(height) / 2.0;
    let radius = (f64::from(width).min(f64::from(height)) / 2.0 - 16.0).max(20.0);
    let mut start = -std::f64::consts::FRAC_PI_2;
    cr.set_line_width(16.0);
    for slice in slices {
        if slice.count == 0 {
            continue;
        }
        let fraction = slice.count as f64 / total as f64;
        let end = start + fraction * std::f64::consts::TAU;
        cr.set_source_rgb(slice.rgba.0, slice.rgba.1, slice.rgba.2);
        cr.arc(center_x, center_y, radius, start + 0.015, end - 0.015);
        let _ = cr.stroke();
        start = end;
    }

    cr.set_source_rgb(0.55, 0.58, 0.63);
    cr.select_font_face("Sans", FontSlant::Normal, FontWeight::Bold);
    cr.set_font_size(24.0);
    let text = format!("{total}");
    if let Ok(extents) = cr.text_extents(&text) {
        cr.move_to(center_x - extents.width() / 2.0, center_y + 2.0);
        let _ = cr.show_text(&text);
    }
    cr.set_font_size(11.0);
    if let Ok(extents) = cr.text_extents(tr("项", "items")) {
        cr.move_to(center_x - extents.width() / 2.0, center_y + 18.0);
        let _ = cr.show_text(tr("项", "items"));
    }
}
