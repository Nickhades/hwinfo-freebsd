//! hwinfo-gui — GTK4 前端（M6）。
//!
//! 规范：除 `window/devd.rs` 的 seqpacket socket 封装外不写 unsafe；
//! 所有耗时采集都在后台线程，结果经 async-channel 回到主线程更新 UI。

mod app;
mod diagnostic;
mod icon;
mod logger;
mod report;
mod theme;
mod widgets;
mod window;

use gtk4 as gtk;

fn main() -> gtk::glib::ExitCode {
    app::run()
}
