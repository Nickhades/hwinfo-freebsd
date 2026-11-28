//! ColumnView 列工厂：TreeExpander + 图标/名称 + 类型/详情列。

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::i18n::tr;

use super::device_list::RowData;

pub fn columns(
    view: &gtk::ColumnView,
    expanded: Rc<RefCell<HashSet<String>>>,
) -> Vec<gtk::ColumnViewColumn> {
    vec![
        make_device_column(view, expanded),
        make_column(tr("类型", "Type"), |row| row.class.clone()),
        make_column(tr("详情", "Details"), |row| row.subtitle.clone()),
    ]
}

fn row_data(object: &glib::Object) -> Option<RowData> {
    let tree_row = object.downcast_ref::<gtk::TreeListRow>()?;
    let item = tree_row.item()?;
    let boxed = item.downcast_ref::<glib::BoxedAnyObject>()?;
    let data = (*boxed.borrow::<RowData>()).clone();
    Some(data)
}

fn make_device_column(
    view: &gtk::ColumnView,
    expanded: Rc<RefCell<HashSet<String>>>,
) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();
    let view = view.clone();
    factory.connect_setup(move |_, item| {
        let row = gtk::Box::new(gtk::Orientation::Horizontal, 4);
        row.set_margin_start(4);
        row.set_margin_end(8);
        let expander = gtk::TreeExpander::new();
        expander.set_indent_for_depth(true);
        expander.set_indent_for_icon(false);
        let icon = gtk::Image::new();
        icon.set_pixel_size(16);
        icon.add_css_class("device-icon");
        let label = gtk::Label::new(None);
        label.set_xalign(0.0);
        label.set_ellipsize(gtk::pango::EllipsizeMode::End);
        row.append(&expander);
        row.append(&icon);
        row.append(&label);
        if let Some(list_item) = item.downcast_ref::<gtk::ListItem>() {
            list_item.set_child(Some(&row));
            super::row_context::attach(&row, list_item, &view);
        }
    });
    factory.connect_bind(move |_, item| {
        let Some(list_item) = item.downcast_ref::<gtk::ListItem>() else {
            return;
        };
        let Some(object) = list_item.item() else {
            return;
        };
        let Some(tree_row) = object.downcast_ref::<gtk::TreeListRow>() else {
            return;
        };
        let Some(data) = row_data(&object) else {
            return;
        };
        // 重建树后按 tree_id 恢复展开状态；记录用户本次的手动展开/折叠。
        {
            let expanded = expanded.clone();
            let tree_id = data.tree_id.clone();
            tree_row.connect_expanded_notify(move |row| {
                if row.is_expanded() {
                    expanded.borrow_mut().insert(tree_id.clone());
                } else {
                    expanded.borrow_mut().remove(&tree_id);
                }
            });
        }
        let Some(parent) = list_item.child() else {
            return;
        };
        let Ok(container) = parent.downcast::<gtk::Box>() else {
            return;
        };
        if let Some(expander) = container
            .first_child()
            .and_then(|child| child.downcast::<gtk::TreeExpander>().ok())
        {
            expander.set_list_row(Some(tree_row));
        }
        if let Some(icon) = container
            .first_child()
            .and_then(|child| child.next_sibling())
            .and_then(|child| child.downcast::<gtk::Image>().ok())
        {
            match crate::icon::texture(&data.icon) {
                Some(texture) => icon.set_paintable(Some(&texture)),
                None => icon.set_icon_name(Some("applications-system-symbolic")),
            }
        }
        container.remove_css_class("tree-child");
        if tree_row.depth() > 0 {
            container.add_css_class("tree-child");
        }
        if let Some(label) = container
            .first_child()
            .and_then(|child| child.next_sibling())
            .and_then(|child| child.next_sibling())
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_text(&data.name);
            // 不在可回收的行 label 上挂 tooltip：GPU 徽标每秒 splice 行时，
            // GTK tooltip 可能仍持有旧 label，销毁后触发 gtk_widget_is_ancestor
            // 的 SIGBUS。设备详情面板已展示同样信息。
            label.set_tooltip_text(None);
        }
    });
    gtk::ColumnViewColumn::builder()
        .title("设备")
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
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
        let Some(data) = row_data(&object) else {
            return;
        };
        if let Some(label) = list_item
            .child()
            .and_then(|child| child.downcast::<gtk::Label>().ok())
        {
            label.set_text(&get(&data));
        }
    });
    gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
}
