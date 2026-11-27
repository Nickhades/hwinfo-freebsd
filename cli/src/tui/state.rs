//! TUI 状态：Tab、树形设备行、选择/滚动、刷新与语言。

use std::collections::HashMap;
use std::time::Instant;

use core_rs::i18n::{self, Lang};
use core_rs::model::{DeviceClass, HardwareModel, SensorKind};
use core_rs::tree::DeviceTree;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Overview,
    Sensors,
    Devices,
    Storage,
}

impl Tab {
    pub const ALL: [Self; 4] = [Self::Overview, Self::Sensors, Self::Devices, Self::Storage];
    pub fn index(self) -> usize {
        match self {
            Self::Overview => 0,
            Self::Sensors => 1,
            Self::Devices => 2,
            Self::Storage => 3,
        }
    }
    pub fn title(self) -> &'static str {
        match self {
            Self::Overview => i18n::tr("概览", "Overview"),
            Self::Sensors => i18n::tr("传感器", "Sensors"),
            Self::Devices => i18n::tr("设备", "Devices"),
            Self::Storage => i18n::tr("存储", "Storage"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DeviceRow {
    pub index: usize,
    pub depth: usize,
    pub name: String,
    pub class: &'static str,
}

pub struct App {
    pub model: HardwareModel,
    pub tab: Tab,
    pub selected: usize,
    pub devices: Vec<DeviceRow>,
    pub show_help: bool,
    pub status: String,
    pub last_sensor: Instant,
    pub lang: Lang,
}

impl App {
    pub fn new(model: HardwareModel) -> Self {
        let devices = flatten(&model);
        Self {
            model,
            tab: Tab::Overview,
            selected: 0,
            devices,
            show_help: false,
            status: i18n::tr("就绪 · ? 帮助 · q 退出", "ready · ? help · q quit").to_owned(),
            last_sensor: Instant::now(),
            lang: i18n::lang(),
        }
    }

    pub fn selected_device(&self) -> Option<&core_rs::model::DeviceInfo> {
        self.devices
            .get(self.selected)
            .and_then(|row| self.model.devices.get(row.index))
    }

    pub fn selected_storage(&self) -> Option<&core_rs::model::StorageDevice> {
        self.model.storage.get(self.selected)
    }

    pub fn current_len(&self) -> usize {
        match self.tab {
            Tab::Overview => 0,
            Tab::Sensors => self.model.sensors.len(),
            Tab::Devices => self.devices.len(),
            Tab::Storage => self.model.storage.len(),
        }
    }

    pub fn move_selection(&mut self, delta: isize) {
        let len = self.current_len();
        if len == 0 {
            return;
        }
        let next = self.selected as isize + delta;
        self.selected = next.clamp(0, len as isize - 1) as usize;
    }

    pub fn select_first(&mut self) {
        self.selected = 0;
    }
    pub fn select_last(&mut self) {
        self.selected = self.current_len().saturating_sub(1);
    }

    pub fn switch_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.selected = 0;
        self.status = format!(
            "{} · {}",
            tab.title(),
            i18n::tr("方向键选择", "arrows to select")
        );
    }

    pub fn next_tab(&mut self) {
        let index = (self.tab.index() + 1) % Tab::ALL.len();
        self.switch_tab(Tab::ALL[index]);
    }

    pub fn prev_tab(&mut self) {
        let index = (self.tab.index() + Tab::ALL.len() - 1) % Tab::ALL.len();
        self.switch_tab(Tab::ALL[index]);
    }

    pub fn toggle_language(&mut self) {
        let next = if self.lang == Lang::Zh {
            Lang::En
        } else {
            Lang::Zh
        };
        i18n::set_lang(next);
        self.lang = next;
        self.status = i18n::tr(
            "语言已切换（重启采集后核心说明同步）",
            "language switched (core notes refresh after r)",
        )
        .to_owned();
    }

    pub fn update_sensors(&mut self) {
        if let Ok(sensors) = core_rs::collector::sensors::collect() {
            self.model.sensors = sensors;
            self.last_sensor = Instant::now();
        }
    }

    pub fn refresh_all(&mut self) {
        match DeviceTree::new().and_then(|tree| core_rs::collector::collect(&tree)) {
            Ok(model) => {
                self.model = model;
                self.devices = flatten(&self.model);
                self.selected = self.selected.min(self.current_len().saturating_sub(1));
                self.status = i18n::tr("已重新采集", "recollected").to_owned();
            }
            Err(err) => self.status = format!("{}: {err}", i18n::tr("采集失败", "collect failed")),
        }
    }
}

fn flatten(model: &HardwareModel) -> Vec<DeviceRow> {
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (index, device) in model.devices.iter().enumerate() {
        match device.parent.map(|parent| parent as usize) {
            Some(parent) if parent < model.devices.len() => {
                children.entry(parent).or_default().push(index)
            }
            _ => roots.push(index),
        }
    }
    let mut rows = Vec::with_capacity(model.devices.len());
    for root in roots {
        push_node(model, root, 0, &children, &mut rows);
    }
    rows
}

fn push_node(
    model: &HardwareModel,
    index: usize,
    depth: usize,
    children: &HashMap<usize, Vec<usize>>,
    rows: &mut Vec<DeviceRow>,
) {
    let Some(device) = model.devices.get(index) else {
        return;
    };
    rows.push(DeviceRow {
        index,
        depth,
        name: device
            .name
            .clone()
            .unwrap_or_else(|| "(unnamed)".to_owned()),
        class: device.class.as_str(),
    });
    if let Some(kids) = children.get(&index) {
        for child in kids {
            push_node(model, *child, depth + 1, children, rows);
        }
    }
}

pub fn sensor_unit(kind: SensorKind) -> &'static str {
    match kind {
        SensorKind::Temperature => "°C",
        SensorKind::Fan => "RPM",
        SensorKind::Voltage => "V",
        SensorKind::Frequency => "MHz",
        SensorKind::Other => "",
    }
}

pub fn is_cpu_temp(sensor: &core_rs::model::SensorReading) -> bool {
    sensor.kind == SensorKind::Temperature && sensor.name.starts_with("dev.cpu.")
}

pub fn class_icon(class: DeviceClass) -> &'static str {
    match class {
        DeviceClass::Cpu => "▣",
        DeviceClass::Pci => "⌘",
        DeviceClass::Usb => "⊙",
        DeviceClass::Storage => "▤",
        _ => "·",
    }
}
