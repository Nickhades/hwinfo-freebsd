//! 后台采集硬件模型并回主线程（从 window/mod.rs 拆出，控制文件行数）。

use std::rc::Rc;

use gtk4 as gtk;

use core_rs::collector;
use core_rs::model::HardwareModel;
use core_rs::DeviceTree;

use super::AppState;

/// 后台采集硬件模型并回主线程（`collect_base` 只做首屏基础信息）。
pub(crate) fn load_model(state: Rc<AppState>) {
    if state.closed.get() || *state.loading_model.borrow() {
        return;
    }
    *state.loading_model.borrow_mut() = true;
    state.status.summary.set_text("正在采集设备树…");
    let (sender, receiver) = async_channel::bounded::<Result<HardwareModel, String>>(1);
    std::thread::spawn(move || {
        let result = DeviceTree::new()
            .and_then(|tree| collector::collect_base(&tree))
            .map_err(|err| err.to_string());
        let _ = sender.send_blocking(result);
    });
    gtk::glib::spawn_future_local(async move {
        match receiver.recv().await {
            Ok(Ok(model)) => state.apply_model(model),
            Ok(Err(err)) => {
                *state.loading_model.borrow_mut() = false;
                state.status.summary.set_text(&format!("采集失败：{err}"));
            }
            Err(_) => {
                *state.loading_model.borrow_mut() = false;
                state.status.summary.set_text("采集通道已关闭");
            }
        }
    });
}
