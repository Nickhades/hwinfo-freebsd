//! 树展开状态：默认展开根总线/桥，重建后按 tree_id 恢复。

use std::cell::RefCell;
use std::collections::HashSet;

use gtk::prelude::*;
use gtk4 as gtk;

use super::device_list::row_from_object;
use super::device_rows::RowKind;

fn row_id(row: &gtk::TreeListRow) -> Option<String> {
    let item = row.item()?;
    row_from_object(&item).map(|data| data.tree_id)
}

pub(super) fn expand_bus_roots(
    tree_model: &gtk::TreeListModel,
    expanded: &RefCell<HashSet<String>>,
) {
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

pub(super) fn restore_expanded(
    tree_model: &gtk::TreeListModel,
    expanded: &RefCell<HashSet<String>>,
) {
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
