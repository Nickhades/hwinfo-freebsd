//! CSV 日志记录（v3.6）：主线程投递采样快照，后台线程写文件并 flush。
//!
//! 表头在打开文件时固定；缺失项留空，保证列对齐。写失败经 async-channel
//! 回到主线程，由 wire 层停止录制并显示状态栏错误。

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use core_rs::model::{BatteryInfo, GpuInfo, SensorKind, SensorReading};
use gtk4 as gtk;

const HEADER: &str = "Timestamp,CPU_Avg_Temp,GPU_Temp,GPU_Load,VRAM_Used,Battery_Pct,Power_Draw\n";

#[derive(Clone)]
pub struct LogSample {
    pub timestamp: String,
    pub cpu_avg_temp: Option<f64>,
    pub gpu_temp: Option<f32>,
    pub gpu_load: Option<u32>,
    pub vram_used_mb: Option<u64>,
    pub battery_pct: Option<f32>,
    pub power_draw_mw: Option<i32>,
}

impl LogSample {
    pub fn new(
        sensors: &[SensorReading],
        gpu: Option<&GpuInfo>,
        battery: Option<&BatteryInfo>,
    ) -> Self {
        let cpu_temps: Vec<f64> = sensors
            .iter()
            .filter(|sensor| {
                sensor.kind == SensorKind::Temperature && sensor.name.starts_with("dev.cpu.")
            })
            .map(|sensor| sensor.value)
            .collect();
        let cpu_avg_temp = if cpu_temps.is_empty() {
            None
        } else {
            Some(cpu_temps.iter().sum::<f64>() / cpu_temps.len() as f64)
        };
        Self {
            timestamp: now_text("%Y-%m-%d %H:%M:%S"),
            cpu_avg_temp,
            gpu_temp: gpu.and_then(|gpu| gpu.temp_c),
            gpu_load: gpu.and_then(|gpu| gpu.load_pct),
            vram_used_mb: gpu.and_then(|gpu| gpu.vram_used_mb),
            battery_pct: battery.and_then(|battery| battery.capacity_percent),
            power_draw_mw: battery.and_then(|battery| battery.rate_mw),
        }
    }

    pub fn csv_line(&self) -> String {
        format!(
            "{},{},{},{},{},{},{}\n",
            self.timestamp,
            opt_fmt(self.cpu_avg_temp, 1),
            opt_fmt(self.gpu_temp.map(f64::from), 1),
            self.gpu_load.map(|v| v.to_string()).unwrap_or_default(),
            self.vram_used_mb.map(|v| v.to_string()).unwrap_or_default(),
            opt_fmt(self.battery_pct.map(f64::from), 1),
            self.power_draw_mw
                .map(|v| v.to_string())
                .unwrap_or_default(),
        )
    }
}

enum Command {
    Sample(LogSample),
    Stop,
}

pub struct CsvRecorder {
    tx: Sender<Command>,
    join: Option<JoinHandle<()>>,
    events: async_channel::Receiver<String>,
    started: Instant,
    path: PathBuf,
}

impl CsvRecorder {
    pub fn start(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref().to_path_buf();
        let file = File::create(&path).map_err(|err| format!("创建 CSV 失败：{err}"))?;
        let mut writer = BufWriter::new(file);
        writer
            .write_all(HEADER.as_bytes())
            .and_then(|_| writer.flush())
            .map_err(|err| format!("写入 CSV 表头失败：{err}"))?;
        let (tx, rx) = mpsc::channel();
        let (event_tx, events) = async_channel::unbounded();
        let join = thread::spawn(move || writer_loop(writer, rx, event_tx));
        Ok(Self {
            tx,
            join: Some(join),
            events,
            started: Instant::now(),
            path,
        })
    }

    pub fn log(&self, sample: LogSample) {
        let _ = self.tx.send(Command::Sample(sample));
    }

    pub fn stop(mut self) {
        let _ = self.tx.send(Command::Stop);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }

    pub fn events(&self) -> async_channel::Receiver<String> {
        self.events.clone()
    }

    pub fn elapsed_label(&self) -> String {
        let secs = self.started.elapsed().as_secs();
        format!(
            "REC {:02}:{:02}:{:02}",
            secs / 3600,
            (secs / 60) % 60,
            secs % 60
        )
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

fn writer_loop(
    mut writer: BufWriter<File>,
    rx: Receiver<Command>,
    events: async_channel::Sender<String>,
) {
    while let Ok(command) = rx.recv() {
        match command {
            Command::Sample(sample) => {
                let result = writer
                    .write_all(sample.csv_line().as_bytes())
                    .and_then(|_| writer.flush());
                if let Err(err) = result {
                    let _ = events.send_blocking(format!("CSV 写入失败：{err}"));
                    return;
                }
            }
            Command::Stop => {
                let _ = writer.flush();
                return;
            }
        }
    }
    let _ = writer.flush();
}

pub fn suggested_name() -> String {
    format!("hwinfo_{}.csv", now_text("%Y%m%d_%H%M%S"))
}

fn now_text(format: &str) -> String {
    gtk::glib::DateTime::now_local()
        .ok()
        .and_then(|datetime| datetime.format(format).ok())
        .map(|text| text.to_string())
        .unwrap_or_else(|| "1970-01-01 00:00:00".to_owned())
}

fn opt_fmt(value: Option<f64>, digits: usize) -> String {
    value
        .map(|value| format!("{value:.digits$}"))
        .unwrap_or_default()
}

/// 日志刷新按 1s 去重：即使 UI 设成 500ms，也最多每秒写一行。
pub fn should_sample(last: Option<Instant>) -> bool {
    last.is_none_or(|last| last.elapsed() >= Duration::from_secs(1))
}

#[cfg(test)]
mod tests {
    use super::{CsvRecorder, LogSample};

    #[test]
    fn csv_header_and_aligned_row() {
        let path = std::env::temp_dir().join(format!("hwinfo-logger-{}.csv", std::process::id()));
        let recorder = CsvRecorder::start(&path).expect("start");
        recorder.log(LogSample {
            timestamp: "2026-11-28 12:00:01".to_owned(),
            cpu_avg_temp: Some(48.5),
            gpu_temp: Some(42.0),
            gpu_load: Some(23),
            vram_used_mb: Some(417),
            battery_pct: Some(88.9),
            power_draw_mw: Some(0),
        });
        recorder.stop();
        let text = std::fs::read_to_string(&path).expect("read");
        let _ = std::fs::remove_file(&path);
        assert!(text.starts_with(
            "Timestamp,CPU_Avg_Temp,GPU_Temp,GPU_Load,VRAM_Used,Battery_Pct,Power_Draw\n"
        ));
        assert!(
            text.contains("2026-11-28 12:00:01,48.5,42.0,23,417,88.9,0"),
            "{text}"
        );
    }
}
