//! 应用入口与装配。

use gtk::prelude::*;
use gtk4 as gtk;

use crate::window;

pub fn run() -> gtk::glib::ExitCode {
    core_rs::i18n::init_from_env();
    let app = gtk::Application::builder()
        .application_id("org.freebsd.hwinfo")
        .build();
    app.connect_activate(window::build);
    app.run()
}
