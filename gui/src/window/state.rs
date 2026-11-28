//! 主窗口状态逻辑：模型应用、Tab 页面填充、选中/深度懒加载、实时传感器刷新。

use std::time::Instant;

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind, SensorReading};

use super::device_list::{RowData, RowKind};
use super::status_bar;
use super::{detail_panel, AppState};
use crate::logger::{self, LogSample};
use crate::widgets::{overview_page, sensor_page, storage_page, summary_page};

impl AppState {
    /// 采集完成：刷新设备列表、概览/传感器/存储页、状态栏并保存模型。
    pub(super) fn apply_model(&self, model: HardwareModel) {
        self.rows.populate(&model);
        summary_page::build(&self.summary_box, &model);
        let overview = overview_page::build(&self.overview_box, &model, &self.pinned.borrow());
        *self.temp_card.borrow_mut() = overview.temp;
        *self.pinned_card.borrow_mut() = Some(overview.pinned);
        *self.sensor_page.borrow_mut() = Some(sensor_page::build_page(
            &self.sensors_box,
            &model,
            self.pinned.clone(),
            self.core_group_expanded.clone(),
            self.load_group_expanded.clone(),
        ));
        storage_page::build_page(&self.storage_box, &model);
        *self.sensor_cards.borrow_mut() = detail_panel::overview(&self.detail, &model);
        self.status
            .summary
            .set_text(&status_bar::summary_text(&model));
        self.device_count.set(model.len());
        *self.model.borrow_mut() = model;
        *self.loading_model.borrow_mut() = false;
        self.auto_load_nvme();
    }

    /// 设备页选中变化：渲染详情并按需触发深度采集；取消选中回到总览。
    pub(super) fn on_selection_changed(&self) {
        let row = self.rows.selected_row();
        match row {
            Some(row) => {
                self.sensor_cards.borrow_mut().clear();
                detail_panel::render(&self.detail, &self.model.borrow(), &row);
                self.maybe_load_deep(&row);
            }
            None => {
                let cards = detail_panel::overview(&self.detail, &self.model.borrow());
                *self.sensor_cards.borrow_mut() = cards;
            }
        }
    }

    /// 1s 实时刷新：传感器页 Sparkline、概览温度卡、设备页总览卡片。
    pub(super) fn update_live_sensors(&self, sensors: &[SensorReading]) {
        let gpu = collector::gpu::collect(&self.model.borrow().devices);
        let battery = collector::battery::collect();
        let cpu_load = collector::cpu_load::collect().ok();
        let history_sample = LogSample::new(sensors, gpu.as_ref(), battery.as_ref());
        {
            let mut history = self.sensor_history.borrow_mut();
            if history.len() >= 300 {
                history.pop_front();
            }
            history.push_back(history_sample);
        }
        if let Some(load) = &cpu_load {
            self.model.borrow_mut().cpu_loads = Some(load.clone());
        }
        self.rows.update_gpu_badge(gpu.as_ref());
        if let Some(page) = self.sensor_page.borrow().as_ref() {
            sensor_page::update(
                page,
                sensors,
                gpu.as_ref(),
                battery.as_ref(),
                cpu_load.as_ref(),
            );
        }

        if let Some(card) = self.temp_card.borrow().as_ref() {
            let max = sensors
                .iter()
                .filter(|sensor| sensor.kind == SensorKind::Temperature)
                .map(|sensor| sensor.value)
                .fold(None, |best, value| {
                    Some(best.map_or(value, |current: f64| current.max(value)))
                });
            if let Some(value) = max {
                card.set_value(&format!("{value:.1}"));
                card.set_status(temp_status(value));
            }
        }

        if let Some(card) = self.pinned_card.borrow().as_ref() {
            card.update(sensors, &self.pinned.borrow());
        }

        let recording = self
            .recorder
            .borrow()
            .as_ref()
            .map(|recorder| recorder.elapsed_label());
        if let Some(recorder) = self.recorder.borrow().as_ref() {
            self.record_label.set_text(&recorder.elapsed_label());
            if logger::should_sample(self.last_log.get()) {
                let nvidia = self.model.borrow().nvidia.clone();
                let log_gpu = gpu.as_ref().or(nvidia.as_ref());
                recorder.log(LogSample::new(sensors, log_gpu, battery.as_ref()));
                self.last_log.set(Some(Instant::now()));
            }
        }
        status_bar::update_live(
            &self.status,
            sensors,
            gpu.as_ref(),
            battery.as_ref(),
            installed_memory(&self.model.borrow()),
            recording.as_deref(),
        );

        let cards = self.sensor_cards.borrow();
        for (name, card) in cards.iter() {
            if let Some(reading) = sensors
                .iter()
                .find(|sensor| sensor.name == *name && sensor.kind == SensorKind::Temperature)
            {
                card.set_value(reading.value);
            }
        }
    }

    fn maybe_load_deep(&self, row: &RowData) {
        if row.kind != RowKind::Device {
            return;
        }
        let index = row.index;
        let needs_deep = {
            let model = self.model.borrow();
            model
                .devices
                .get(index)
                .map(|device| {
                    device.class == DeviceClass::Pci
                        && device.pci.is_none()
                        && device.nvme.is_none()
                })
                .unwrap_or(false)
        };
        if needs_deep {
            self.start_deep(index, row.name.clone());
        }
    }

    /// 启动一次后台深度采集（已加载/进行中的设备跳过）。
    fn start_deep(&self, index: usize, name: String) {
        if self.loading.borrow().contains(&index) {
            return;
        }
        self.loading.borrow_mut().insert(index);
        let sender = self.deep_tx.clone();
        std::thread::spawn(move || {
            let result = collector::collect_device_deep(&name).map_err(|err| err.to_string());
            let _ = sender.send_blocking((index, result));
        });
    }

    /// 首次模型到达后自动补 NVMe 控制器深度数据：存储页/概览无需用户
    /// 先去设备页点 nvme0，也能显示 6% 磨损/温度；非 root 会回填说明文字。
    fn auto_load_nvme(&self) {
        let targets: Vec<(usize, String)> = {
            let model = self.model.borrow();
            model
                .devices
                .iter()
                .enumerate()
                .filter_map(|(index, device)| {
                    if device.class != DeviceClass::Pci || device.nvme.is_some() {
                        return None;
                    }
                    let name = device.name.clone()?;
                    let desc = device
                        .desc
                        .as_deref()
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if name.starts_with("nvme") || desc.contains("nvm express") {
                        Some((index, name))
                    } else {
                        None
                    }
                })
                .collect()
        };
        for (index, name) in targets {
            self.start_deep(index, name);
        }
    }

    /// 深度结果回填：重建详情，并刷新概览（NVMe 健康）与存储页。
    pub(super) fn refresh_detail_if(&self, index: usize) {
        let model = self.model.borrow();
        let selected = self.rows.selected_row();
        if let Some(row) = selected {
            if row.kind == RowKind::Device && row.index == index {
                detail_panel::render(&self.detail, &model, &row);
            }
        }
        let overview = overview_page::build(&self.overview_box, &model, &self.pinned.borrow());
        *self.temp_card.borrow_mut() = overview.temp;
        *self.pinned_card.borrow_mut() = Some(overview.pinned);
        storage_page::build_page(&self.storage_box, &model);
    }
}

fn temp_status(value: f64) -> &'static str {
    if value < 60.0 {
        "good"
    } else if value < 80.0 {
        "warn"
    } else {
        "bad"
    }
}

fn installed_memory(model: &HardwareModel) -> u64 {
    model
        .smbios
        .as_ref()
        .map(|smbios| {
            smbios
                .memory
                .iter()
                .filter(|memory| memory.installed)
                .map(|memory| memory.size_bytes)
                .sum()
        })
        .unwrap_or(0)
}
