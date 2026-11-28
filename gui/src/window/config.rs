//! 轻量配置持久化（v3.4）：窗口大小 / 最后 Tab / 过滤 / 刷新率 / 展开状态。
//!
//! 不依赖 GSettings schema；文件路径 `$XDG_CONFIG_HOME/hwinfo-freebsd/config.ini`
//! （默认 `~/.config/...`），纯 key=value，解析失败一路回退默认值。

use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::prelude::*;
use gtk4 as gtk;

use super::device_rows::DeviceFilter;
use super::AppState;

#[derive(Debug, Clone)]
pub struct Config {
    pub width: i32,
    pub height: i32,
    pub tab: String,
    pub show_internal: bool,
    pub filter: u32,
    pub refresh_index: u32,
    pub expanded: HashSet<String>,
    pub pinned: HashSet<String>,
    pub lang: String,
    pub core_group_expanded: bool,
    pub load_group_expanded: bool,
    loaded: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            width: 1180,
            height: 760,
            tab: "summary".to_owned(),
            show_internal: false,
            filter: 0,
            refresh_index: 1,
            expanded: HashSet::new(),
            pinned: HashSet::new(),
            lang: "zh".to_owned(),
            core_group_expanded: false,
            load_group_expanded: false,
            loaded: false,
        }
    }
}

pub fn load() -> Config {
    let mut cfg = Config::default();
    let Ok(text) = fs::read_to_string(path()) else {
        return cfg;
    };
    cfg.loaded = true;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        match key {
            "width" => cfg.width = value.parse().unwrap_or(cfg.width).max(900),
            "height" => cfg.height = value.parse().unwrap_or(cfg.height).max(600),
            "tab" => cfg.tab = value.to_owned(),
            "show_internal" => cfg.show_internal = value == "true",
            "filter" => cfg.filter = value.parse().unwrap_or(cfg.filter).min(2),
            "refresh_index" => {
                cfg.refresh_index = value.parse().unwrap_or(cfg.refresh_index).min(3)
            }
            "expanded" => {
                cfg.expanded = value
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            "lang" => cfg.lang = value.to_ascii_lowercase(),
            "core_group_expanded" => cfg.core_group_expanded = value == "true",
            "load_group_expanded" => cfg.load_group_expanded = value == "true",
            "pinned" => {
                cfg.pinned = value
                    .split(',')
                    .map(str::trim)
                    .filter(|item| !item.is_empty())
                    .map(str::to_owned)
                    .collect();
            }
            _ => {}
        }
    }
    cfg
}

pub fn apply(state: &Rc<AppState>, cfg: &Config) {
    state.rows.set_show_all(cfg.show_internal);
    if cfg.loaded {
        state.rows.set_initial_expanded(cfg.expanded.clone());
    }
    state.rows.set_filter(filter_from_index(cfg.filter));

    state.show_all_switch.set_active(cfg.show_internal);
    state.filter.set_selected(cfg.filter);
    state.refresh_rate.set_selected(cfg.refresh_index);
    if std::env::var("HWINFO_TAB").is_err() && !cfg.tab.is_empty() {
        state.stack.set_visible_child_name(&cfg.tab);
    }
}

pub fn file_text() -> Option<String> {
    fs::read_to_string(path()).ok()
}

pub fn save(state: &Rc<AppState>) {
    let mut cfg = Config {
        width: state.window.width().max(900),
        height: state.window.height().max(600),
        tab: state
            .stack
            .visible_child_name()
            .map(|name| name.to_string())
            .unwrap_or_else(|| "overview".to_owned()),
        show_internal: state.show_all_switch.is_active(),
        filter: state.filter.selected().min(2),
        refresh_index: state.refresh_rate.selected().min(3),
        expanded: state.rows.expanded_ids(),
        pinned: state.pinned.borrow().clone(),
        lang: if core_rs::i18n::is_en() {
            "en".to_owned()
        } else {
            "zh".to_owned()
        },
        core_group_expanded: state.core_group_expanded.get(),
        load_group_expanded: state.load_group_expanded.get(),
        loaded: false,
    };
    if cfg.expanded.is_empty() {
        cfg.expanded = HashSet::new();
    }
    let path = path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let expanded: Vec<String> = cfg.expanded.iter().cloned().collect();
    let pinned: Vec<String> = cfg.pinned.iter().cloned().collect();
    let text = format!(
        "width={}\nheight={}\ntab={}\nshow_internal={}\nfilter={}\nrefresh_index={}\nexpanded={}\npinned={}\nlang={}\ncore_group_expanded={}\nload_group_expanded={}\n",
        cfg.width,
        cfg.height,
        cfg.tab,
        cfg.show_internal,
        cfg.filter,
        cfg.refresh_index,
        expanded.join(","),
        pinned.join(","),
        cfg.lang,
        cfg.core_group_expanded,
        cfg.load_group_expanded
    );
    let tmp = path.with_extension("tmp");
    if fs::write(&tmp, text).is_ok() {
        let _ = fs::rename(&tmp, &path);
    }
}

pub fn interval_ms(index: u32) -> u64 {
    match index {
        0 => 500,
        2 => 2000,
        3 => 0,
        _ => 1000,
    }
}

pub fn filter_from_index(index: u32) -> DeviceFilter {
    match index {
        1 => DeviceFilter::Storage,
        2 => DeviceFilter::Network,
        _ => DeviceFilter::All,
    }
}

fn path() -> PathBuf {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))
        .unwrap_or_else(|| PathBuf::from("/tmp"));
    base.join("hwinfo-freebsd/config.ini")
}
