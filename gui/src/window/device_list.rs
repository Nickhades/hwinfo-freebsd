//! 设备拓扑：`TreeListModel` + `ColumnView`，真实父子层级 + 内部节点过滤。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;

use core_rs::model::HardwareModel;

pub use super::device_rows::{RowData, RowKind};
use super::tree_model::TreeRow;

pub struct RowsView {
    root_store: gio::ListStore,
    /// tree_id → 子节点 ListStore；TreeListModel 的 create_func 从这里取。
    children: Rc<RefCell<HashMap<String, gio::ListStore>>>,
    /// 保留 TreeListModel 生命周期（ColumnView 持有 selection → model）。
    tree_model: gtk::TreeListModel,
    pub selection: gtk::SingleSelection,
    pub view: gtk::ColumnView,
    show_all: Cell<bool>,
}

impl RowsView {
    pub fn new() -> Self {
        let root_store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let children: Rc<RefCell<HashMap<String, gio::ListStore>>> =
            Rc::new(RefCell::new(HashMap::new()));
        let create_children = children.clone();
        let tree_model = gtk::TreeListModel::new(root_store.clone(), false, false, move |object| {
            let boxed = object.downcast_ref::<glib::BoxedAnyObject>()?;
            let tree_id = boxed.borrow::<RowData>().tree_id.clone();
            create_children
                .borrow()
                .get(&tree_id)
                .cloned()
                .map(|store| store.upcast())
        });
        let selection = gtk::SingleSelection::new(Some(tree_model.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);
        let view = gtk::ColumnView::new(Some(selection.clone()));
        view.set_show_row_separators(true);
        view.set_show_column_separators(false);
        view.add_css_class("panel");
        for column in super::device_columns::columns(&view) {
            view.append_column(&column);
        }
        Self {
            root_store,
            children,
            tree_model,
            selection,
            view,
            show_all: Cell::new(false),
        }
    }

    pub fn populate(&self, model: &HardwareModel) {
        self.root_store.remove_all();
        self.children.borrow_mut().clear();
        for root in super::tree_model::build(model, self.show_all.get()) {
            self.install(None, root);
        }
        glib::idle_add_local_once({
            let tree_model = self.tree_model.clone();
            move || expand_bus_roots(&tree_model)
        });
    }

    fn install(&self, parent: Option<&gio::ListStore>, node: TreeRow) {
        // 必须先登记 child model，再 append 本行：TreeListModel 在 append 时
        // 同步调用 create_func，晚一步就会误判 is_expandable=false。
        let tree_id = node.row.tree_id.clone();
        let child_store = if node.children.is_empty() {
            None
        } else {
            let store = gio::ListStore::new::<glib::BoxedAnyObject>();
            self.children.borrow_mut().insert(tree_id, store.clone());
            Some(store)
        };
        let boxed = glib::BoxedAnyObject::new(node.row);
        match parent {
            Some(parent) => parent.append(&boxed),
            None => self.root_store.append(&boxed),
        }
        if let Some(child_store) = child_store {
            for child in node.children {
                self.install(Some(&child_store), child);
            }
        }
    }

    pub fn set_show_all(&self, show_all: bool) {
        self.show_all.set(show_all);
    }

    pub fn selected_row(&self) -> Option<RowData> {
        let item = self.selection.selected_item()?;
        row_from_object(&item)
    }
}

pub(crate) fn row_from_object(object: &glib::Object) -> Option<RowData> {
    if let Some(tree_row) = object.downcast_ref::<gtk::TreeListRow>() {
        let item = tree_row.item()?;
        let boxed = item.downcast_ref::<glib::BoxedAnyObject>()?;
        return Some((*boxed.borrow::<RowData>()).clone());
    }
    let boxed = object.downcast_ref::<glib::BoxedAnyObject>()?;
    Some((*boxed.borrow::<RowData>()).clone())
}

fn expand_bus_roots(tree_model: &gtk::TreeListModel) {
    for position in 0..tree_model.n_items() {
        let Some(row) = tree_model.child_row(position) else {
            continue;
        };
        if !row.is_expandable() {
            continue;
        }
        let Some(item) = row.item() else {
            continue;
        };
        let Some(data) = row_from_object(&item) else {
            continue;
        };
        if data.kind != RowKind::Device {
            continue;
        }
        row.set_expanded(true);

        // 根总线展开后再展开 bridge（pcib/xhci），让用户一眼看到
        // pcib1 → vgapci0/hdac0 这一级；CPU/USB/存储合成组保持折叠。
        let Some(children) = row.children() else {
            continue;
        };
        for child_position in 0..children.n_items() {
            let Some(child) = row.child_row(child_position) else {
                continue;
            };
            if !child.is_expandable() {
                continue;
            }
            let Some(child_item) = child.item() else {
                continue;
            };
            let Some(child_data) = row_from_object(&child_item) else {
                continue;
            };
            if ["pcib", "xhci", "ehci", "uhub"]
                .iter()
                .any(|prefix| child_data.name.to_ascii_lowercase().starts_with(prefix))
            {
                child.set_expanded(true);
            }
        }
    }
}
