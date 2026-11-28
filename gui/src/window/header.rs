//! 主窗口顶栏：品牌标题 + Tab 切换器 + 刷新 / 主题按钮。

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;

use crate::icon;
use crate::theme::Theme;

pub struct Header {
    pub bar: gtk::HeaderBar,
    pub refresh: gtk::Button,
    pub export: gtk::Button,
    pub refresh_rate: gtk::DropDown,
    pub theme: gtk::ToggleButton,
    pub diagnostic: gtk::Button,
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
    let subtitle = gtk::Label::new(Some(tr(
        "硬件信息矩阵 · 实时仪表盘",
        "Hardware Matrix · Live Dashboard",
    )));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    title_text.append(&title);
    title_text.append(&subtitle);
    title_box.append(&title_text);
    bar.set_title_widget(Some(&title_box));
    bar.pack_start(switcher);

    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some(tr("重新采集", "Refresh")));
    let export = gtk::Button::from_icon_name("document-save-symbolic");
    export.set_tooltip_text(Some(tr(
        "导出 JSON / 文本报告",
        "Export JSON / text report",
    )));
    let dark = initial_theme == Theme::Dark;
    let theme = gtk::ToggleButton::with_label(if dark {
        tr("浅色", "Light")
    } else {
        tr("暗色", "Dark")
    });
    theme.set_active(dark);
    let record = gtk::ToggleButton::new();
    record.set_icon_name("media-record-symbolic");
    record.set_tooltip_text(Some(tr(
        "开始 / 停止 CSV 记录",
        "Start / stop CSV recording",
    )));
    record.add_css_class("record-button");
    let record_label = gtk::Label::new(None);
    record_label.add_css_class("record-label");
    record_label.set_visible(false);
    let diagnostic = gtk::Button::from_icon_name("document-save-symbolic");
    diagnostic.set_tooltip_text(Some(tr(
        "导出诊断 ZIP（可选序列号脱敏）",
        "Export diagnostic ZIP (optional serial numbers)",
    )));
    let refresh_rate = gtk::DropDown::from_strings(&[
        tr("500 ms", "500 ms"),
        tr("1 s", "1 s"),
        tr("2 s", "2 s"),
        tr("暂停", "Pause"),
    ]);
    refresh_rate.set_selected(1);
    refresh_rate.set_tooltip_text(Some(tr(
        "传感器采样间隔（热插拔仍由 devd 实时监听）",
        "Sensor sample interval (hotplug still via devd)",
    )));
    bar.pack_end(&theme);
    bar.pack_end(&refresh);
    bar.pack_end(&record_label);
    bar.pack_end(&record);
    bar.pack_end(&export);
    bar.pack_end(&diagnostic);
    bar.pack_end(&refresh_rate);

    Header {
        bar,
        refresh,
        export,
        refresh_rate,
        theme,
        diagnostic,
        record,
        record_label,
    }
}
