//! 左侧设备列表：GTK4 `ColumnView`（虚拟化，300+ 节点不卡顿）+ 行数据构建。
//!
//! 行顺序：设备树 → USB 设备 → 存储磁盘；`RowKind` 决定右侧详情用哪个 widget。

use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;

use core_rs::model::HardwareModel;

use crate::widgets::detail_common::format_bytes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowKind {
    Device,
    Usb,
    Storage,
}

/// ColumnView 中一行对应的数据（BoxedAnyObject 包装，无需 GObject 子类）。
#[derive(Debug, Clone)]
pub struct RowData {
    pub kind: RowKind,
    pub index: usize,
    pub name: String,
    pub class: String,
    pub subtitle: String,
}

pub struct RowsView {
    pub store: gio::ListStore,
    pub selection: gtk::SingleSelection,
    pub view: gtk::ColumnView,
}

impl RowsView {
    pub fn new() -> Self {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk::SingleSelection::new(Some(store.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);
        let view = gtk::ColumnView::new(Some(selection.clone()));
        view.set_show_row_separators(true);
        view.set_show_column_separators(false);
        view.add_css_class("panel");
        view.append_column(&make_column("设备", |row| row.name.clone()));
        view.append_column(&make_column("类型", |row| row.class.clone()));
        view.append_column(&make_column("详情", |row| row.subtitle.clone()));
        Self {
            store,
            selection,
            view,
        }
    }

    pub fn populate(&self, model: &HardwareModel) {
        self.store.remove_all();
        self.populate_devices(model);
        self.populate_usb(model);
        self.populate_storage(model);
    }

    fn populate_devices(&self, model: &HardwareModel) {
        for (index, device) in model.devices.iter().enumerate() {
            let row = RowData {
                kind: RowKind::Device,
                index,
                name: device
                    .name
                    .clone()
                    .unwrap_or_else(|| "(未命名设备)".to_owned()),
                class: device.class.as_str().to_owned(),
                subtitle: device
                    .desc
                    .clone()
                    .or_else(|| device.location.clone())
                    .or_else(|| device.driver.clone())
                    .unwrap_or_else(|| "-".to_owned()),
            };
            self.store.append(&glib::BoxedAnyObject::new(row));
        }
    }

    fn populate_usb(&self, model: &HardwareModel) {
        for (index, usb) in model.usb_devices.iter().enumerate() {
            let row = RowData {
                kind: RowKind::Usb,
                index,
                name: usb.display_name(),
                class: "usb".to_owned(),
                subtitle: format!(
                    "{} · {} · {}",
                    usb.vendor_product(),
                    usb.speed_name(),
                    usb.bus
                ),
            };
            self.store.append(&glib::BoxedAnyObject::new(row));
        }
    }

    /// 存储磁盘行：容量 · 驱动 · 分区数（例 `476.9 GiB · nda · 3 分区`）。
    fn populate_storage(&self, model: &HardwareModel) {
        for (index, disk) in model.storage.iter().enumerate() {
            let size = disk
                .size_bytes
                .map(format_bytes)
                .unwrap_or_else(|| "-".to_owned());
            let row = RowData {
                kind: RowKind::Storage,
                index,
                name: disk.name.clone(),
                class: "storage".to_owned(),
                subtitle: format!(
                    "{size} · {} · {} 分区",
                    disk.driver.as_deref().unwrap_or("-"),
                    disk.partitions.len()
                ),
            };
            self.store.append(&glib::BoxedAnyObject::new(row));
        }
    }

    pub fn selected_row(&self) -> Option<RowData> {
        let item = self.selection.selected_item()?;
        let boxed = item.downcast_ref::<glib::BoxedAnyObject>()?;
        let row: RowData = (*boxed.borrow::<RowData>()).clone();
        Some(row)
    }

    pub fn clear_selection(&self) {
        self.selection.set_selected(gtk::INVALID_LIST_POSITION);
    }
}

fn make_column(title: &str, get: fn(&RowData) -> String) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        label.set_margin_start(8);
        label.set_margin_end(8);
        if let Some(list_item) = item.downcast_ref::<gtk::ListItem>() {
            list_item.set_child(Some(&label));
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(list_item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(object) = list_item.item() else {
            return;
        };
        let Some(boxed) = object.downcast_ref::<glib::BoxedAnyObject>() else {
            return;
        };
        let row = boxed.borrow::<RowData>();
        if let Some(label) = list_item
            .child()
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_text(&get(&row));
        }
    });
    gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
}
