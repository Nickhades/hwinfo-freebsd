//! 设备列表：虚拟化 `ColumnView` + 内部设备过滤 + 行数据委托。
//!
//! 行顺序：设备树 → USB 设备 → 存储磁盘；默认隐藏 `unknown` 内部节点，
//! 可用“显示内部设备”开关恢复。列/行构造在 `device_rows`。

use std::cell::Cell;

use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;

use core_rs::model::{DeviceClass, HardwareModel};

pub use super::device_rows::{RowData, RowKind};

pub struct RowsView {
    pub store: gio::ListStore,
    pub selection: gtk::SingleSelection,
    pub view: gtk::ColumnView,
    show_all: Cell<bool>,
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
        for column in super::device_rows::columns(&view) {
            view.append_column(&column);
        }
        Self {
            store,
            selection,
            view,
            show_all: Cell::new(false),
        }
    }

    pub fn populate(&self, model: &HardwareModel) {
        self.store.remove_all();
        for (index, device) in model.devices.iter().enumerate() {
            if !self.show_all.get() && device.class == DeviceClass::Unknown {
                continue;
            }
            self.store
                .append(&glib::BoxedAnyObject::new(super::device_rows::device_row(
                    index, device,
                )));
        }
        for (index, usb) in model.usb_devices.iter().enumerate() {
            self.store
                .append(&glib::BoxedAnyObject::new(super::device_rows::usb_row(
                    index, usb,
                )));
        }
        for (index, disk) in model.storage.iter().enumerate() {
            self.store
                .append(&glib::BoxedAnyObject::new(super::device_rows::storage_row(
                    index, disk,
                )));
        }
    }

    /// 显示/隐藏 unknown 内部设备（恢复时由调用方重新 populate）。
    pub fn set_show_all(&self, show_all: bool) {
        self.show_all.set(show_all);
    }

    pub fn selected_row(&self) -> Option<RowData> {
        let item = self.selection.selected_item()?;
        let boxed = item.downcast_ref::<glib::BoxedAnyObject>()?;
        let row: RowData = (*boxed.borrow::<RowData>()).clone();
        Some(row)
    }
}
