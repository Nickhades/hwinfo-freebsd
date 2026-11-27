//! GPU 采集：有 AMDGPU 传感器才返回 Some；用设备树补全可读名称。

use crate::ffi;
use crate::i18n::tr;
use crate::model::{DeviceInfo, GpuInfo};

pub fn collect(devices: &[DeviceInfo]) -> Option<GpuInfo> {
    let mut gpu = ffi::gpu::read().ok().flatten()?;
    if let Some(device_name) = gpu.device_name.as_deref() {
        if let Some(device) = devices
            .iter()
            .find(|device| device.name.as_deref() == Some(device_name))
        {
            if let Some(desc) = device.desc.as_deref().filter(|desc| !desc.is_empty()) {
                gpu.name = format!("{}（{}）", gpu.name, desc);
            }
        }
    }
    Some(gpu)
}

/// NVIDIA 探测：优先 nvidia-smi（严格 700ms 超时）；无驱动/命令时仅返回
/// PCI devinfo 识别出的占位信息，温度/负载保持 None，不伪造。
pub fn collect_nvidia(devices: &[DeviceInfo]) -> Option<GpuInfo> {
    let device = nvidia_device(devices)?;
    let device_name = device.name.clone();
    let node_present = std::path::Path::new("/dev/nvidiactl").exists();
    let fallback_note = if node_present {
        tr(
            "检测到 /dev/nvidiactl；内核传感器 ioctl 尚未实现，且 nvidia-smi 不可用",
            "/dev/nvidiactl found, but kernel sensor ioctl is not implemented and nvidia-smi is unavailable",
        )
    } else {
        tr(
            "未加载 NVIDIA 驱动或 nvidia-smi 不可用；无传感器数据",
            "NVIDIA driver not loaded or nvidia-smi unavailable; no sensor data",
        )
    };
    let mut gpu = GpuInfo {
        name: format!(
            "NVIDIA GPU（{}）",
            device_name.as_deref().unwrap_or("vgapci")
        ),
        vendor: "NVIDIA".to_owned(),
        temp_c: None,
        load_pct: None,
        vram_total_mb: None,
        vram_used_mb: None,
        sclk_mhz: None,
        mclk_mhz: None,
        device_name,
        note: Some(fallback_note.to_owned()),
    };
    if let Some((temp, load, used, total)) = query_nvidia_smi() {
        gpu.temp_c = temp;
        gpu.load_pct = load;
        gpu.vram_used_mb = used;
        gpu.vram_total_mb = total;
        gpu.note = None;
    }
    Some(gpu)
}

fn nvidia_device(devices: &[DeviceInfo]) -> Option<&DeviceInfo> {
    devices.iter().find(|device| {
        let pnp = device.pnpinfo.as_deref().unwrap_or("").to_ascii_lowercase();
        pnp.contains("vendor=0x10de")
            && device
                .pci_class_code
                .is_some_and(|code| (code >> 16) == 0x03)
    })
}

type NvidiaSample = (Option<f32>, Option<u32>, Option<u64>, Option<u64>);

fn query_nvidia_smi() -> Option<NvidiaSample> {
    let mut child = std::process::Command::new("nvidia-smi")
        .args([
            "--query-gpu=temperature.gpu,utilization.gpu,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(700);
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                if !status.success() {
                    return None;
                }
                let output = child.wait_with_output().ok()?;
                let text = String::from_utf8_lossy(&output.stdout);
                let line = text.lines().next()?.trim();
                let fields: Vec<&str> = line.split(',').map(str::trim).collect();
                if fields.len() != 4 {
                    return None;
                }
                let temp = fields[0].parse::<f32>().ok();
                let load = fields[1].parse::<u32>().ok();
                let used = fields[2].parse::<u64>().ok();
                let total = fields[3].parse::<u64>().ok();
                return Some((temp, load, used, total));
            }
            Ok(None) => {}
            Err(_) => return None,
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}
