//! 设备列表行右键菜单：复制名称 / 复制该行 JSON。
//!
//! 挂载在每个 ListItem 的行容器上（ColumnView 容器级 gesture 收不到子项事件）；
//! JSON 在 `RowsView::populate` 时已预计算进 RowData，回调不需要借用模型。

use gtk::prelude::*;
use gtk4 as gtk;

use super::device_list::RowData;

pub fn attach(row: &gtk::Box, list_item: &gtk::ListItem, view: &gtk::ColumnView) {
    let gesture = gtk::GestureClick::new();
    gesture.set_button(3);
    gesture.set_propagation_phase(gtk::PropagationPhase::Capture);
    let row_widget = row.clone();
    let view = view.clone();
    let item = list_item.clone();
    gesture.connect_pressed(move |gesture, _n, x, y| {
        let Some(object) = item.item() else {
            return;
        };
        let Some(boxed) = object.downcast_ref::<gtk::glib::BoxedAnyObject>() else {
            return;
        };
        let data = (*boxed.borrow::<RowData>()).clone();

        // 以稳定的 ColumnView 作为 Popover parent：行可能在列表滚动时被回收，
        // 以行控件为 parent 会产生悬垂并在后续事件中崩溃。
        #[allow(deprecated)] // GTK4.12 起建议用 compute_point，但此 API 仍可用
        let offset = row_widget
            .translate_coordinates(&view, 0.0, 0.0)
            .unwrap_or((0.0, 0.0));
        let popover = gtk::Popover::new();
        popover.set_parent(&view);
        popover.set_pointing_to(Some(&gtk::gdk::Rectangle::new(
            offset.0 as i32 + x as i32,
            offset.1 as i32 + y as i32,
            1,
            1,
        )));
        let menu = gtk::Box::new(gtk::Orientation::Vertical, 2);
        menu.add_css_class("context-menu");

        let copy_name = gtk::Button::with_label("复制设备名称");
        let name = data.name.clone();
        let p1 = popover.clone();
        copy_name.connect_clicked(move |_| {
            set_clipboard(&name);
            p1.popdown();
        });

        let copy_json = gtk::Button::with_label("复制该设备 JSON");
        let json = data.json.clone();
        let p2 = popover.clone();
        copy_json.connect_clicked(move |_| {
            set_clipboard(&json);
            p2.popdown();
        });

        menu.append(&copy_name);
        menu.append(&copy_json);
        popover.set_child(Some(&menu));
        popover.connect_closed(|popover| popover.unparent());
        popover.popup();
        gesture.set_state(gtk::EventSequenceState::Claimed);
    });
    row.add_controller(gesture);
}

fn set_clipboard(text: &str) {
    if let Some(display) = gtk::gdk::Display::default() {
        display.clipboard().set_text(text);
    }
}
