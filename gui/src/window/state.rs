//! 主窗口状态逻辑：模型应用、选中/深度懒加载、传感器卡片刷新。

use core_rs::collector;
use core_rs::model::{DeviceClass, HardwareModel, SensorKind, SensorReading};

use super::device_list::{RowData, RowKind};
use super::status_bar;
use super::{detail_panel, AppState};

impl AppState {
    /// 采集完成：刷新列表 / 总览 / 状态栏并保存模型。
    pub(super) fn apply_model(&self, model: HardwareModel) {
        self.rows.populate(&model);
        *self.sensor_cards.borrow_mut() = detail_panel::overview(&self.detail, &model);
        self.status.set_text(&status_bar::summary_text(&model));
        self.device_count.set(model.len());
        *self.model.borrow_mut() = model;
        *self.loading_model.borrow_mut() = false;
    }

    /// 列表选中变化：渲染详情并按需触发深度采集；取消选中回到总览。
    pub(super) fn on_selection_changed(&self) {
        let row = self.rows.selected_row();
        match row {
            Some(row) => {
                // 详情页会重建内容，丢弃总览卡片引用（避免对已销毁控件重复刷新）。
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

    /// 用最新传感器读数刷新总览卡片（按传感器全名匹配；缺失的保留旧值）。
    pub(super) fn update_sensor_cards(&self, sensors: &[SensorReading]) {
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

    /// PCI 设备首次选中时后台深度采集（失败只写 depth_note，不打断 UI）。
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
        if !needs_deep || self.loading.borrow().contains(&index) {
            return;
        }
        self.loading.borrow_mut().insert(index);
        let name = row.name.clone();
        let sender = self.deep_tx.clone();
        std::thread::spawn(move || {
            let result = collector::collect_device_deep(&name).map_err(|err| err.to_string());
            let _ = sender.send_blocking((index, result));
        });
    }

    /// 深度采集结果回填后，仅当该设备仍被选中时重建详情。
    pub(super) fn refresh_detail_if(&self, index: usize) {
        let selected = self.rows.selected_row();
        if let Some(row) = selected {
            if row.kind == RowKind::Device && row.index == index {
                detail_panel::render(&self.detail, &self.model.borrow(), &row);
            }
        }
    }
}
