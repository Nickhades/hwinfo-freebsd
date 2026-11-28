//! GTK4 主窗口：Tab 仪表盘骨架 + 异步采集 + 深度懒加载 + 双主题。
//!
//! 结构：HeaderBar（品牌 / StackSwitcher / 刷新 / 主题）+ Stack（概览 / 传感器 /
//! 设备 / 存储）+ 状态栏。设备页内是虚拟化列表 + 按需详情；本文件只做装配，
//! 页面内容由 `state` 在模型到达后填充，定时刷新在 `timers`。

use std::cell::{Cell, RefCell};
use std::collections::{HashSet, VecDeque};
use std::rc::Rc;
use std::time::Instant;

use gtk4 as gtk;

use core_rs::model::HardwareModel;
use core_rs::DeviceDeep;

use crate::logger::CsvRecorder;
use crate::theme::Theme;
use crate::widgets::metric_card::MetricCard;
use crate::widgets::pinned_card::PinnedCard;
use crate::widgets::sensor_card::SensorCard;
use crate::widgets::sensor_page::SensorPage;
use crate::window::device_list::RowsView;
use crate::window::status_bar::StatusBar;
pub(crate) use load::load_model;

mod config;
mod cpu_group;
mod detail_panel;
mod devd;
mod device_columns;
mod device_list;
mod device_rows;
pub(crate) mod focus;
mod header;
mod load;
mod root_hint;
mod row_context;
mod state;
mod status_bar;
mod tabs;
mod timers;
pub(crate) mod tree_expand;
pub(crate) mod tree_model;
mod tree_query;
mod wire;

pub struct AppState {
    rows: RowsView,
    detail: gtk::Box,
    summary_box: gtk::Box,
    overview_box: gtk::Box,
    sensors_box: gtk::Box,
    storage_box: gtk::Box,
    window: gtk::ApplicationWindow,
    stack: gtk::Stack,
    show_all_switch: gtk::Switch,
    filter: gtk::DropDown,
    refresh_rate: gtk::DropDown,
    status: StatusBar,
    provider: gtk::CssProvider,
    theme: RefCell<Theme>,
    model: RefCell<HardwareModel>,
    loading: RefCell<HashSet<usize>>,
    /// 设备页的实时传感器卡片（详情总览重建时整体替换）。
    sensor_cards: RefCell<Vec<(String, SensorCard)>>,
    /// 传感器页图表/长条/标签句柄（刷新率可调）。
    sensor_page: RefCell<Option<SensorPage>>,
    /// 当前传感器定时器 source（用于 500ms/1s/2s/暂停切换）。
    sensor_timer: RefCell<Option<gtk::glib::SourceId>>,
    /// 概览页温度卡（1s 刷新）。
    temp_card: RefCell<Option<MetricCard>>,
    pinned: Rc<RefCell<HashSet<String>>>,
    pinned_card: RefCell<Option<PinnedCard>>,
    recorder: RefCell<Option<CsvRecorder>>,
    last_log: Cell<Option<Instant>>,
    record_label: gtk::Label,
    sensor_history: RefCell<VecDeque<crate::logger::LogSample>>,
    core_group_expanded: Rc<Cell<bool>>,
    load_group_expanded: Rc<Cell<bool>>,
    loading_model: RefCell<bool>,
    closed: Cell<bool>,
    device_count: Cell<usize>,
    deep_tx: async_channel::Sender<(usize, Result<DeviceDeep, String>)>,
}

mod build;
pub use build::build;
