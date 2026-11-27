//! 仪表盘大数值卡：标题 + 大号数值 + 单位 + 状态色。

use gtk::prelude::*;
use gtk4 as gtk;

/// 一张指标卡；状态色通过 CSS class `good` / `warn` / `bad` 控制。
pub struct MetricCard {
    root: gtk::Box,
    value: gtk::Label,
}

impl MetricCard {
    pub fn new(title: &str, unit: &str) -> Self {
        let root = gtk::Box::new(gtk::Orientation::Vertical, 4);
        root.add_css_class("card");
        root.add_css_class("metric-card");
        root.set_hexpand(true);

        let title = gtk::Label::new(Some(title));
        title.set_xalign(0.0);
        title.add_css_class("metric-title");

        let number_row = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        let value = gtk::Label::new(Some("—"));
        value.set_xalign(0.0);
        value.add_css_class("metric-value");
        let unit = gtk::Label::new(Some(unit));
        unit.set_xalign(0.0);
        unit.set_valign(gtk::Align::End);
        unit.add_css_class("metric-unit");
        number_row.append(&value);
        number_row.append(&unit);

        root.append(&title);
        root.append(&number_row);
        Self { root, value }
    }

    pub fn set_value(&self, text: &str) {
        self.value.set_text(text);
    }

    /// 清除旧状态色并设置新状态（`good` / `warn` / `bad`；空串=无）。
    pub fn set_status(&self, status: &str) {
        for class in ["good", "warn", "bad"] {
            self.value.remove_css_class(class);
        }
        if !status.is_empty() {
            self.value.add_css_class(status);
        }
    }

    pub fn widget(&self) -> gtk::Widget {
        self.root.clone().upcast()
    }
}
