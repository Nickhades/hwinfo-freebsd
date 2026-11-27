//! 设备拓扑：`TreeListModel` + `ColumnView`，真实父子层级 + 内部节点过滤。

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};
use gtk4 as gtk;

use core_rs::model::{GpuInfo, HardwareModel};

pub use super::device_rows::{DeviceFilter, RowData, RowKind};
use super::tree_model::TreeRow;

pub struct RowsView {
    root_store: gio::ListStore,
    /// tree_id → 子节点 ListStore；TreeListModel 的 create_func 从这里取。
    children: Rc<RefCell<HashMap<String, gio::ListStore>>>,
    /// tree_id → (所在 ListStore, 行号)；实时徽标只 splice 这一行。
    locations: Rc<RefCell<HashMap<String, (gio::ListStore, u32)>>>,
    /// 保留 TreeListModel 生命周期（ColumnView 持有 selection → model）。
    tree_model: gtk::TreeListModel,
    pub selection: gtk::SingleSelection,
    pub view: gtk::ColumnView,
    show_all: Cell<bool>,
    filter: Cell<DeviceFilter>,
    expanded: Rc<RefCell<HashSet<String>>>,
    initialized: Cell<bool>,
}

impl RowsView {
    pub fn new() -> Self {
        let root_store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let children: Rc<RefCell<HashMap<String, gio::ListStore>>> =
            Rc::new(RefCell::new(HashMap::new()));
        let expanded: Rc<RefCell<HashSet<String>>> = Rc::new(RefCell::new(HashSet::new()));
        let locations = Rc::new(RefCell::new(HashMap::new()));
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
        for column in super::device_columns::columns(&view, expanded.clone()) {
            view.append_column(&column);
        }
        Self {
            root_store,
            children,
            tree_model,
            selection,
            view,
            show_all: Cell::new(false),
            filter: Cell::new(DeviceFilter::All),
            expanded,
            locations,
            initialized: Cell::new(false),
        }
    }

    pub fn populate(&self, model: &HardwareModel) {
        self.root_store.remove_all();
        self.children.borrow_mut().clear();
        self.locations.borrow_mut().clear();
        for root in super::tree_model::build(model, self.show_all.get(), self.filter.get()) {
            self.install(None, root);
        }
        let first_population = !self.initialized.replace(true);
        glib::idle_add_local_once({
            let tree_model = self.tree_model.clone();
            let expanded = self.expanded.clone();
            move || {
                if first_population {
                    expand_bus_roots(&tree_model, &expanded);
                } else {
                    restore_expanded(&tree_model, &expanded);
                }
            }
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
            self.children
                .borrow_mut()
                .insert(tree_id.clone(), store.clone());
            Some(store)
        };
        let boxed = glib::BoxedAnyObject::new(node.row);
        let (store, position) = match parent {
            Some(parent) => {
                let position = parent.n_items();
                parent.append(&boxed);
                (parent.clone(), position)
            }
            None => {
                let position = self.root_store.n_items();
                self.root_store.append(&boxed);
                (self.root_store.clone(), position)
            }
        };
        self.locations
            .borrow_mut()
            .insert(tree_id, (store, position));
        if let Some(child_store) = child_store {
            for child in node.children {
                self.install(Some(&child_store), child);
            }
        }
    }

    pub fn set_show_all(&self, show_all: bool) {
        self.show_all.set(show_all);
    }

    pub fn set_filter(&self, filter: DeviceFilter) {
        self.filter.set(filter);
    }

    pub fn set_initial_expanded(&self, ids: HashSet<String>) {
        *self.expanded.borrow_mut() = ids;
        self.initialized.set(true);
    }

    pub fn expanded_ids(&self) -> HashSet<String> {
        self.expanded.borrow().clone()
    }

    /// 只替换 GPU 对应行，不重建 TreeListModel；展开/选中状态保持不变。
    pub fn update_gpu_badge(&self, gpu: Option<&GpuInfo>) {
        let Some(gpu) = gpu else {
            return;
        };
        let Some(device_name) = gpu.device_name.as_deref() else {
            return;
        };
        let badge = format!(
            "[{} | {}]",
            gpu.temp_c
                .map(|value| format!("{value:.0}°C"))
                .unwrap_or_else(|| "-".to_owned()),
            gpu.load_pct
                .map(|value| format!("{value}%"))
                .unwrap_or_else(|| "-".to_owned())
        );
        for (store, position) in self.locations.borrow().values() {
            let Some(object) = store.item(*position) else {
                continue;
            };
            let Some(mut row) = row_from_object(&object) else {
                continue;
            };
            if row.name != device_name {
                continue;
            }
            row.subtitle = format!("{badge} · {}", strip_badge(&row.subtitle));
            store.splice(*position, 1, &[glib::BoxedAnyObject::new(row)]);
        }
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

fn row_id(row: &gtk::TreeListRow) -> Option<String> {
    let item = row.item()?;
    row_from_object(&item).map(|data| data.tree_id)
}

fn expand_bus_roots(tree_model: &gtk::TreeListModel, expanded: &RefCell<HashSet<String>>) {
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
        if let Some(id) = row_id(&row) {
            expanded.borrow_mut().insert(id);
        }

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
                if let Some(id) = row_id(&child) {
                    expanded.borrow_mut().insert(id);
                }
            }
        }
    }
}

/// 重建后恢复用户上次的展开状态（内存级；刷新/过滤重建都保持）。
fn restore_expanded(tree_model: &gtk::TreeListModel, expanded: &RefCell<HashSet<String>>) {
    let saved = expanded.borrow().clone();
    for position in 0..tree_model.n_items() {
        let Some(row) = tree_model.child_row(position) else {
            continue;
        };
        restore_row(&row, &saved);
    }
}

fn restore_row(row: &gtk::TreeListRow, saved: &HashSet<String>) {
    let Some(id) = row_id(row) else {
        return;
    };
    if saved.contains(&id) && row.is_expandable() {
        row.set_expanded(true);
    }
    if !row.is_expanded() {
        return;
    }
    let Some(children) = row.children() else {
        return;
    };
    for position in 0..children.n_items() {
        if let Some(child) = row.child_row(position) {
            restore_row(&child, saved);
        }
    }
}

/// 去掉实时徽标前缀，保留原始 subtitle。
fn strip_badge(subtitle: &str) -> &str {
    if let Some(rest) = subtitle.strip_prefix('[') {
        if let Some(end) = rest.find("] · ") {
            return &rest[end + 4..];
        }
    }
    subtitle
}
