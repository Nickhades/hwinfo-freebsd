//! 主窗口顶栏：品牌标题 + Tab 切换器 + 刷新 / 主题按钮。

use gtk::prelude::*;
use gtk4 as gtk;

use crate::icon;
use crate::theme::Theme;

pub struct Header {
    pub bar: gtk::HeaderBar,
    pub refresh: gtk::Button,
    pub export: gtk::Button,
    pub theme: gtk::ToggleButton,
}

pub fn build(initial_theme: Theme, switcher: &gtk::StackSwitcher) -> Header {
    let bar = gtk::HeaderBar::new();
    let title_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    title_box.append(&icon::brand_image());
    let title_text = gtk::Box::new(gtk::Orientation::Vertical, 0);
    let title = gtk::Label::new(Some("FreeBSD HWINFO"));
    title.set_xalign(0.0);
    title.add_css_class("title");
    let subtitle = gtk::Label::new(Some("硬件信息矩阵 · v2 仪表盘"));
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
    bar.pack_end(&theme);
    bar.pack_end(&refresh);
    bar.pack_end(&export);

    Header {
        bar,
        refresh,
        export,
        theme,
    }
}
