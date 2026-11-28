//! Tab 页面装配：概览 / 传感器 / 设备 / 存储。
//!
//! 只负责构建静态容器与 Stack 切换，不处理数据；`window::state` 在模型到达后
//! 往各页容器里填内容。

use gtk::prelude::*;
use gtk4 as gtk;

use super::device_list::RowsView;
use core_rs::i18n::tr;

pub struct Tabs {
    pub stack: gtk::Stack,
    pub switcher: gtk::StackSwitcher,
    pub summary: gtk::Box,
    pub overview: gtk::Box,
    pub sensors: gtk::Box,
    pub storage: gtk::Box,
    pub rows: RowsView,
    pub detail: gtk::Box,
    pub show_all: gtk::Switch,
    pub filter: gtk::DropDown,
    pub search: gtk::SearchEntry,
}

pub fn build() -> Tabs {
    let stack = gtk::Stack::builder()
        .transition_type(gtk::StackTransitionType::Crossfade)
        .vexpand(true)
        .hexpand(true)
        .build();
    let switcher = gtk::StackSwitcher::builder()
        .stack(&stack)
        .halign(gtk::Align::Center)
        .build();
    switcher.add_css_class("tab-switcher");

    let summary = page_box();
    let overview = page_box();
    let sensors = page_box();
    let storage = page_box();
    stack.add_titled(&scroll(&summary), Some("summary"), tr("摘要", "Summary"));
    stack.add_titled(&scroll(&overview), Some("overview"), tr("概览", "Overview"));
    stack.add_titled(&scroll(&sensors), Some("sensors"), tr("传感器", "Sensors"));

    let rows = RowsView::new();
    let list_scroll = gtk::ScrolledWindow::builder()
        .child(&rows.view)
        .width_request(500)
        .vexpand(true)
        .build();
    let detail = gtk::Box::new(gtk::Orientation::Vertical, 6);
    detail.add_css_class("detail-panel");
    let detail_scroll = gtk::ScrolledWindow::builder()
        .child(&detail)
        .hexpand(true)
        .vexpand(true)
        .build();
    let paned = gtk::Paned::new(gtk::Orientation::Horizontal);
    paned.set_start_child(Some(&list_scroll));
    paned.set_end_child(Some(&detail_scroll));
    paned.set_position(500);
    paned.set_vexpand(true);

    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    toolbar.add_css_class("tab-toolbar");
    let label = gtk::Label::new(Some(tr(
        "设备拓扑（总线层级）",
        "Device topology (bus hierarchy)",
    )));
    label.set_xalign(0.0);
    label.add_css_class("section-title");
    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    let search = gtk::SearchEntry::new();
    search.set_placeholder_text(Some(tr(
        "搜索设备 / 驱动 / PNP ID",
        "Search device / driver / PNP ID",
    )));
    search.set_width_chars(22);
    toolbar.append(&search);
    let filter = gtk::DropDown::from_strings(&[
        tr("全部视图", "All devices"),
        tr("仅存储", "Storage only"),
        tr("仅网络", "Network only"),
    ]);
    filter.set_selected(0);
    filter.set_tooltip_text(Some(tr(
        "快速隔离存储/网络相关节点",
        "Quickly isolate storage/network nodes",
    )));
    toolbar.append(&filter);
    let show_label = gtk::Label::new(Some(tr("显示内部设备", "Show internal devices")));
    show_label.add_css_class("subtitle");
    let show_all = gtk::Switch::new();
    show_all.set_valign(gtk::Align::Center);
    show_all.set_tooltip_text(Some(tr(
        "显示 unknown 类内部节点（nexus/ram/acpi…）",
        "Show unknown internal nodes (nexus/ram/acpi...)",
    )));
    toolbar.append(&label);
    toolbar.append(&spacer);
    toolbar.append(&show_label);
    toolbar.append(&show_all);
    let devices = gtk::Box::new(gtk::Orientation::Vertical, 0);
    devices.append(&toolbar);
    devices.append(&paned);
    stack.add_titled(&devices, Some("devices"), tr("设备", "Devices"));
    stack.add_titled(&scroll(&storage), Some("storage"), tr("存储", "Storage"));

    stack.set_visible_child_name("summary");

    Tabs {
        stack,
        switcher,
        summary,
        overview,
        sensors,
        storage,
        rows,
        detail,
        show_all,
        filter,
        search,
    }
}

fn page_box() -> gtk::Box {
    let page = gtk::Box::new(gtk::Orientation::Vertical, 10);
    page.add_css_class("dashboard");
    page.set_valign(gtk::Align::Start);
    page
}

fn scroll(page: &gtk::Box) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(page)
        .hexpand(true)
        .vexpand(true)
        .build()
}
