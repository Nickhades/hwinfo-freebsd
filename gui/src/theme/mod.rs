//! 双主题：CSS 变量注入（无硬编码颜色）+ 运行时切换。

use gtk4 as gtk;

pub mod dark;
pub mod light;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    Light,
    Dark,
}

/// 安装 CssProvider（整个 display 生效，priority = APPLICATION）。
/// 初始主题：`HWINFO_THEME=dark` 可强制暗色，默认浅色。
pub fn initial() -> Theme {
    match std::env::var("HWINFO_THEME").as_deref() {
        Ok("dark") | Ok("Dark") => Theme::Dark,
        _ => Theme::Light,
    }
}

pub fn install(initial_theme: Theme) -> gtk::CssProvider {
    set_theme(initial_theme);
    let provider = gtk::CssProvider::new();
    provider.load_from_string(&match initial_theme {
        Theme::Dark => dark::css(),
        Theme::Light => light::css(),
    });
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }
    provider
}

/// 切换主题：重新加载 CSS（@define-color 变量整体替换）。
pub fn apply(provider: &gtk::CssProvider, theme: Theme) {
    set_theme(theme);
    match theme {
        Theme::Light => provider.load_from_string(&light::css()),
        Theme::Dark => provider.load_from_string(&dark::css()),
    }
}

/// 让 GTK 内建主题（按钮/滚动条等）与我们的主题变量保持一致。
///
/// 本机桌面使用 Pop-dark（XSettings），若不显式指定，ColumnView/HeaderBar 会
/// 继承系统暗色主题而与我们的 CSS 变量冲突。这里固定使用 GTK 内置 Adwaita
/// 的明/暗变体，保证两套主题在任何桌面主题下都一致。
fn set_theme(theme: Theme) {
    if let Some(settings) = gtk::Settings::default() {
        settings.set_gtk_theme_name(Some("Adwaita"));
        settings.set_gtk_application_prefer_dark_theme(theme == Theme::Dark);
    }
}

/// 两个主题共用同一套选择器，仅变量不同。
pub const COMMON_CSS: &str = r#"
window { background-color: @bg-base; color: @fg-primary; }
headerbar, .titlebar { background-image: none; background-color: @bg-panel; color: @fg-primary; border-bottom: 1px solid @border; }
headerbar button { background-image: none; background-color: @bg-panel; color: @fg-primary; border: 1px solid @border; }
headerbar button:hover { background-color: alpha(@accent, 0.15); }
columnview, listview, columnview listview, scrolledwindow { background-color: @bg-panel; color: @fg-primary; }
columnview header button { background-image: none; background-color: @bg-panel; color: @fg-dim; border: none; box-shadow: none; }
columnview row, listview row { background-color: transparent; color: @fg-primary; }
columnview row:selected, listview row:selected { background-color: alpha(@accent, 0.18); color: @fg-primary; }
.panel { background-color: @bg-panel; }
.detail-panel { background-color: @bg-panel; padding: 14px; }
.sensor-card { background-color: alpha(@accent, 0.06); border-radius: 10px; }
.title { font-weight: bold; font-size: 16px; }
.subtitle { color: @fg-dim; font-size: 12px; }
.muted { color: @fg-dim; }
.partition-row { padding: 1px 0; }
.field-name { color: @fg-dim; font-size: 12px; }
.field-value { font-size: 13px; }
.section-title { font-weight: bold; margin-top: 10px; color: @accent; }
.warn-banner { background-image: none; background-color: @warn-bg; color: @warn-fg; padding: 6px 8px; border-radius: 4px; }
.status-bar { background-color: @bg-panel; color: @fg-dim; padding: 4px 10px; font-size: 12px; }
.badge { background-color: @badge-bg; color: @badge-fg; border-radius: 3px; padding: 1px 6px; font-size: 11px; }
progressbar trough { background-color: @border; border-radius: 4px; }
progressbar progress { background-color: @accent; border-radius: 4px; }

/* 仪表盘 / 传感器页 / 状态色（v2） */
.dashboard { padding: 12px; }
.card { background-color: @bg-panel; border: 1px solid @border; border-radius: 10px; padding: 12px; }
.metric-card { min-height: 76px; }
.metric-title { color: @fg-dim; font-size: 12px; }
.metric-value { font-size: 26px; font-weight: bold; }
.metric-unit { color: @fg-dim; font-size: 12px; }
.good { color: @good; }
.warn { color: @warn; }
.bad { color: @bad; }
.device-icon { opacity: 0.85; }
.detail-grid { margin-top: 4px; }
.detail-grid .field-name { font-size: 11px; }
.detail-grid .field-value { font-size: 13px; }
.detail-frame { border: 1px solid @border; border-radius: 6px; margin: 4px 0; }
.detail-frame > label { color: @accent; font-weight: bold; font-size: 12px; padding: 1px 6px; }
.summary-grid { margin-top: 4px; }
.summary-frame { border: 1px solid @border; border-radius: 8px; margin: 2px; }
.summary-frame > label { color: @accent; font-weight: bold; font-size: 12px; padding: 1px 6px; }
.summary-value { font-size: 12px; font-weight: 500; }
.sensor-table { margin-top: 2px; }
.sensor-table-header { color: @fg-dim; font-size: 10px; font-weight: bold; border-bottom: 1px solid @border; padding-bottom: 2px; }
.sensor-progress { min-height: 4px; }
progressbar.sensor-progress trough { min-height: 4px; border-radius: 2px; }
progressbar.sensor-progress progress { min-height: 4px; border-radius: 2px; }
.tree-child { border-left: 1px dashed alpha(@border, 0.85); padding-left: 2px; }
.breadcrumb { color: @fg-dim; font-size: 12px; padding: 2px 0 6px 0; }
.protocol-stack { background-color: alpha(@bg-base, 0.35); border-radius: 6px; padding: 6px 8px; margin: 2px 0; }
.protocol-stack .field-name { font-size: 11px; }
.protocol-stack .field-value { font-size: 12px; }
.protocol-stack .warn, .warn-banner ~ .warn { color: @warn; }
.protocol-stack .good { color: @good; }
.protocol-arrow { color: @fg-dim; font-size: 10px; padding: 0; }
.sensor-row { padding: 6px 4px; border-bottom: 1px solid @border; }
.sensor-name { color: @fg-dim; font-size: 12px; }
.sensor-value { font-size: 15px; font-weight: bold; }
.storage-title { font-size: 15px; }
.sparkline { background-color: transparent; color: @accent; }
.partition-row { color: @fg-dim; font-size: 12px; }
progressbar.bar-good progress { background-color: @good; }
progressbar.bar-warn progress { background-color: @warn; }
progressbar.bar-bad progress { background-color: @bad; }
.cpu-load-bar { min-height: 5px; }
progressbar.cpu-load-bar trough { min-height: 5px; border-radius: 2px; }
progressbar.cpu-load-bar progress { min-height: 5px; border-radius: 2px; }
progressbar.load-low progress { background-color: @good; }
progressbar.load-mid progress { background-color: @warn; }
progressbar.load-high progress { background-color: @bad; }
stackswitcher { background: transparent; }
stackswitcher > button { padding: 4px 14px; }
"#;
