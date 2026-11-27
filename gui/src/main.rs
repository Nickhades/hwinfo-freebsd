//! hwinfo-gui — GTK4 前端（M6）。
//!
//! 规范：本 crate 不写 unsafe（SSOT §13.2）；所有耗时采集都在后台线程，
//! 结果经 async-channel 回到主线程更新 UI。

mod app;
mod icon;
mod theme;
mod widgets;
mod window;

use gtk4 as gtk;

fn main() -> gtk::glib::ExitCode {
    app::run()
}
