//! 焦点安全：销毁/替换控件前，把 GTK 焦点移出即将销毁的子树，避免
//! `gtk_widget_is_ancestor()` 持有已释放指针导致 SIGBUS。

use gtk::prelude::*;
use gtk4 as gtk;

pub(crate) fn focus_inside(widget: &impl IsA<gtk::Widget>) -> bool {
    let widget = widget.clone().upcast::<gtk::Widget>();
    let Some(root) = widget.root() else {
        return false;
    };
    let Ok(window) = root.downcast::<gtk::Window>() else {
        return false;
    };
    let Some(focus) = gtk::prelude::GtkWindowExt::focus(&window) else {
        return false;
    };
    focus.is_ancestor(&widget)
}

/// 若焦点位于该子树内，先 `set_focus(None)` 再让调用方销毁控件。
pub(crate) fn clear_focus_if_inside(widget: &impl IsA<gtk::Widget>) {
    if !focus_inside(widget) {
        return;
    }
    let widget = widget.clone().upcast::<gtk::Widget>();
    let Some(root) = widget.root() else {
        return;
    };
    if let Ok(window) = root.downcast::<gtk::Window>() {
        gtk::prelude::GtkWindowExt::set_focus(&window, None::<&gtk::Widget>);
    }
}
