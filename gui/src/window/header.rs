//! 主窗口顶栏：品牌标题 + Tab 切换器 + 刷新 / 主题按钮。

use gtk::prelude::*;
use gtk4 as gtk;

use crate::icon;
use crate::theme::Theme;

pub struct Header {
    pub bar: gtk::HeaderBar,
    pub refresh: gtk::Button,
    pub export: gtk::Button,
    pub refresh_rate: gtk::DropDown,
    pub theme: gtk::ToggleButton,
    pub record: gtk::ToggleButton,
    pub record_label: gtk::Label,
}

pub fn build(initial_theme: Theme, switcher: &gtk::StackSwitcher) -> Header {
    let bar = gtk::HeaderBar::new();
    let title_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title_box.append(&icon::brand_image());
    let title_text = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let title = gtk::Label::new(Some("FreeBSD HWINFO"));
    title.set_xalign(0.0);
    title.add_css_class("title");
    let subtitle = gtk::Label::new(Some("硬件信息矩阵 · v3 仪表盘"));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    title_text.append(&title);
    title_text.append(&subtitle);
    title_box.append(&title_text);
    bar.set_title_widget(Some(&title_box));
    bar.pack_start(switcher);

    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some("重新采集"));
    let export = gtk::Button::from_icon_name("document-save-symbolic");
    export.set_tooltip_text(Some("导出 JSON / 文本报告"));
    let dark = initial_theme == Theme::Dark;
    let theme = gtk::ToggleButton::with_label(if dark { "浅色" } else { "暗色" });
    theme.set_active(dark);
    let record = gtk::ToggleButton::new();
    record.set_icon_name("media-record-symbolic");
    record.set_tooltip_text(Some("开始 / 停止 CSV 记录"));
    record.add_css_class("record-button");
    let record_label = gtk::Label::new(None);
    record_label.add_css_class("record-label");
    record_label.set_visible(false);
    let refresh_rate = gtk::DropDown::from_strings(&["500 ms", "1 s", "2 s", "暂停"]);
    refresh_rate.set_selected(1);
    refresh_rate.set_tooltip_text(Some("传感器采样间隔（热插拔仍由 devd 实时监听）"));
    bar.pack_end(&theme);
    bar.pack_end(&refresh);
    bar.pack_end(&record_label);
    bar.pack_end(&record);
    bar.pack_end(&export);
    bar.pack_end(&refresh_rate);

    Header {
        bar,
        refresh,
        export,
        refresh_rate,
        theme,
        record,
        record_label,
    }
}
