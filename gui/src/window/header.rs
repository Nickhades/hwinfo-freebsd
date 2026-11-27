//! 主窗口顶栏：品牌标题 + 刷新 / 系统总览 / 主题切换按钮。

use gtk::prelude::*;
use gtk4 as gtk;

use crate::icon;
use crate::theme::Theme;

/// 顶栏控件集合（信号由主窗口状态层连接）。
pub struct Header {
    pub bar: gtk::HeaderBar,
    pub refresh: gtk::Button,
    pub system: gtk::Button,
    pub theme: gtk::ToggleButton,
}

pub fn build(initial_theme: Theme) -> Header {
    let bar = gtk::HeaderBar::new();
    let title_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title_box.append(&icon::brand_image());
    let title_text = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let title = gtk::Label::new(Some("FreeBSD HWINFO"));
    title.set_xalign(0.0);
    title.add_css_class("title");
    let subtitle = gtk::Label::new(Some("硬件信息矩阵"));
    subtitle.set_xalign(0.0);
    subtitle.add_css_class("subtitle");
    title_text.append(&title);
    title_text.append(&subtitle);
    title_box.append(&title_text);
    bar.set_title_widget(Some(&title_box));

    let refresh = gtk::Button::from_icon_name("view-refresh-symbolic");
    refresh.set_tooltip_text(Some("重新采集"));
    let system = gtk::Button::with_label("系统");
    system.set_tooltip_text(Some("显示 SMBIOS / 传感器 / 网络总览"));
    let dark = initial_theme == Theme::Dark;
    let theme = gtk::ToggleButton::with_label(if dark { "浅色" } else { "暗色" });
    theme.set_active(dark);
    bar.pack_end(&theme);
    bar.pack_end(&refresh);
    bar.pack_end(&system);

    Header {
        bar,
        refresh,
        system,
        theme,
    }
}
