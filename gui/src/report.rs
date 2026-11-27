//! 导出报告（v2.2）：JSON（完整模型）或 HWiNFO 风格文本，FileChooserNative 选择路径。

use std::fs;

use gtk::prelude::*;
use gtk4 as gtk;

use core_rs::model::HardwareModel;

/// 弹出保存对话框；`parent` 用于模态归属。
pub fn choose(parent: &gtk::ApplicationWindow, model: &HardwareModel) {
    let dialog = gtk::FileDialog::builder()
        .title("导出硬件报告")
        .initial_name("hwinfo-report.json")
        .modal(true)
        .build();
    let filters = gtk::gio::ListStore::new::<gtk::FileFilter>();
    let json_filter = gtk::FileFilter::new();
    json_filter.set_name(Some("JSON 报告"));
    json_filter.add_suffix("json");
    filters.append(&json_filter);
    let text_filter = gtk::FileFilter::new();
    text_filter.set_name(Some("文本报告"));
    text_filter.add_suffix("txt");
    filters.append(&text_filter);
    dialog.set_filters(Some(&filters));

    let model = model.clone();
    dialog.save(Some(parent), gtk::gio::Cancellable::NONE, move |result| {
        let Ok(file) = result else {
            return;
        };
        let Some(path) = file.path() else {
            return;
        };
        let is_text = path
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("txt"));
        let content = if is_text {
            core_rs::report::text(&model)
        } else {
            serde_json::to_string_pretty(&model)
                .map(|json| format!("{json}\n"))
                .unwrap_or_else(|err| format!("序列化失败：{err}"))
        };
        if let Err(err) = fs::write(&path, content) {
            eprintln!("导出报告失败 {}: {err}", path.display());
        }
    });
}
