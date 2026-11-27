//! 后台定时任务：传感器读数 1s 刷新（Sparkline/仪表盘）+ 设备树 5s 热插拔检测。

use std::rc::Rc;

use gtk4 as gtk;

use core_rs::collector;
use core_rs::DeviceTree;

use super::load_model;
use super::AppState;

/// 启动传感器实时刷新（只重采 sysctl 读数，不重采设备树）。
pub fn start_sensor_refresh(state: &Rc<AppState>) {
    let state = state.clone();
    gtk::glib::timeout_add_seconds_local(1, move || {
        if let Ok(sensors) = collector::sensors::collect() {
            state.update_live_sensors(&sensors);
        }
        gtk::glib::ControlFlow::Continue
    });
}

/// 启动热插拔检测：每 5 秒轻量 walk 设备树计数，数量变化（如 kldload）则自动重采。
pub fn start_hotplug_watch(state: &Rc<AppState>) {
    let state = state.clone();
    gtk::glib::timeout_add_seconds_local(5, move || {
        if *state.loading_model.borrow() {
            return gtk::glib::ControlFlow::Continue;
        }
        let Ok(tree) = DeviceTree::new() else {
            return gtk::glib::ControlFlow::Continue;
        };
        let mut count = 0usize;
        if tree
            .walk(|_| {
                count += 1;
                true
            })
            .is_err()
        {
            return gtk::glib::ControlFlow::Continue;
        }
        let previous = state.device_count.get();
        if previous != 0 && previous != count {
            load_model(state.clone());
        }
        gtk::glib::ControlFlow::Continue
    });
}
