//! 后台事件：传感器读数 1s 刷新 + devd 事件驱动的热插拔（v2.4）。
//!
//! 主路径监听 `/var/run/devd.seqpacket.pipe`：收到 ACPI/USB/GEOM 等事件后
//! 防抖 250ms 重采模型；socket 不可用时才回退 15s 轻量设备计数轮询。

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use gtk4 as gtk;

use core_rs::collector;
use core_rs::DeviceTree;

use super::devd;
use super::load_model;
use super::AppState;

/// 重启传感器刷新（500ms/1s/2s；0 = 暂停），只重采 sysctl 读数。
pub fn restart_sensor_refresh(state: &Rc<AppState>, interval_ms: u64) {
    if let Some(source) = state.sensor_timer.borrow_mut().take() {
        source.remove();
    }
    if interval_ms == 0 {
        return;
    }
    let state_for_timer = state.clone();
    let source = gtk::glib::timeout_add_local(Duration::from_millis(interval_ms), move || {
        if state_for_timer.closed.get() {
            return gtk::glib::ControlFlow::Break;
        }
        if let Ok(sensors) = collector::sensors::collect() {
            state_for_timer.update_live_sensors(&sensors);
        }
        gtk::glib::ControlFlow::Continue
    });
    *state.sensor_timer.borrow_mut() = Some(source);
}

/// 启动热插拔监听：优先 devd seqpacket；不可用时回退 15s 轮询。
pub fn start_hotplug_watch(state: &Rc<AppState>) {
    match devd::spawn_listener() {
        Ok(receiver) => start_devd_events(state, receiver),
        Err(err) => {
            eprintln!("devd 不可用，回退 15s 轮询：{err}");
            start_fallback_poll(state);
        }
    }
}

fn start_devd_events(state: &Rc<AppState>, receiver: async_channel::Receiver<String>) {
    let pending = Rc::new(Cell::new(false));
    let state_for_events = state.clone();
    glib::spawn_future_local(async move {
        while let Ok(event) = receiver.recv().await {
            if !is_hardware_event(&event) || pending.replace(true) {
                continue;
            }
            let state = state_for_events.clone();
            let pending = pending.clone();
            glib::timeout_add_local_once(Duration::from_millis(250), move || {
                pending.set(false);
                if !*state.loading_model.borrow() {
                    load_model(state.clone());
                }
            });
        }
    });
}

fn is_hardware_event(event: &str) -> bool {
    event.contains("system=")
        || event.contains("subsystem=")
        || event.contains("type=")
        || event.contains("nomatch")
}

/// 兜底：低频轻量 walk 计数，避免 devd 不可用时完全失去热插拔。
fn start_fallback_poll(state: &Rc<AppState>) {
    let state = state.clone();
    gtk::glib::timeout_add_seconds_local(15, move || {
        if state.closed.get() {
            return gtk::glib::ControlFlow::Break;
        }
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
