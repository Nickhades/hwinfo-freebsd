//! 极简双语文案：中文/English 全局切换。
//!
//! 用 `tr(zh, en)` 就近翻译，避免集中 key 表与漏翻；GUI/CLI 共用同一个
//! 进程级语言设置。默认中文，可用 `HWINFO_LANG=en` 或 CLI `--lang en`。

use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

static LANG: AtomicU8 = AtomicU8::new(0); // 0 = zh, 1 = en

pub fn set_lang(lang: Lang) {
    LANG.store(matches!(lang, Lang::En) as u8, Ordering::Relaxed);
}

pub fn lang() -> Lang {
    if LANG.load(Ordering::Relaxed) == 1 {
        Lang::En
    } else {
        Lang::Zh
    }
}

pub fn is_en() -> bool {
    lang() == Lang::En
}

/// 进程启动时解析：`HWINFO_LANG=en|zh`，否则默认中文。
pub fn init_from_env() {
    if let Ok(value) = std::env::var("HWINFO_LANG") {
        if value.to_ascii_lowercase().starts_with("en") {
            set_lang(Lang::En);
        } else if value.to_ascii_lowercase().starts_with("zh") {
            set_lang(Lang::Zh);
        }
    }
}

/// 就近翻译：根据当前语言返回中文或英文静态串。
pub fn tr(zh: &'static str, en: &'static str) -> &'static str {
    if is_en() {
        en
    } else {
        zh
    }
}

/// 对已知 UI 标签做精确翻译；未知文本原样返回。
///
/// 详情/表格等大量 label 通过少数 helper 创建，集中在这里翻译可覆盖主要界面。
pub fn text(zh: &str) -> String {
    if !is_en() {
        return zh.to_owned();
    }
    let en = match zh {
        "分类" => "Class",
        "驱动" => "Driver",
        "描述" => "Description",
        "位置" => "Location",
        "深度" => "Depth",
        "厂商" => "Vendor",
        "品牌" => "Brand",
        "型号" => "Model",
        "容量" => "Capacity",
        "类型" => "Type",
        "序列号" => "Serial",
        "温度" => "Temperature",
        "频率" => "Frequency",
        "风扇" => "Fan",
        "电压" => "Voltage",
        "负载" => "Load",
        "显存" => "VRAM",
        "磨损" => "Wear",
        "可用备用" => "Available spare",
        "不可纠正" => "Uncorrectable",
        "循环次数" => "Cycles",
        "循环次数未知" => "Cycles unknown",
        "电池" => "Battery",
        "电池健康" => "Battery health",
        "充电中" => "charging",
        "硬件信息矩阵" => "Hardware Matrix",
        "传感器" => "Sensors",
        "传感器不可用" => "sensors unavailable",
        "设备" => "Devices",
        "存储" => "Storage",
        "存储磁盘" => "Storage disks",
        "存储与健康" => "Storage & Health",
        "内存" => "Memory",
        "网络接口" => "Network interfaces",
        "网络" => "Network",
        "未知" => "Unknown",
        "其他传感器" => "Other sensors",
        "系统概览" => "System overview",
        "设备拓扑" => "Device topology",
        "设备拓扑（总线层级）" => "Device topology (bus hierarchy)",
        "显示内部设备" => "Show internal devices",
        "搜索设备 / 驱动 / PNP ID" => "Search device / driver / PNP ID",
        "全部视图" => "All devices",
        "仅存储" => "Storage only",
        "仅网络" => "Network only",
        "概览" => "Overview",
        "设备页" => "Devices",
        "重新采集" => "Refresh",
        "导出 JSON / 文本报告" => "Export JSON / text report",
        "开始 / 停止 CSV 记录" => "Start / stop CSV recording",
        "传感器采样间隔（热插拔仍由 devd 实时监听）" => {
            "Sensor sample interval (hotplug still via devd)"
        }
        "暗色" => "Dark",
        "浅色" => "Light",
        "正在采集设备树…" => "Collecting device tree…",
        "全量模式" => "Full mode",
        "受限模式" => "Limited mode",
        "CPU 温度" => "CPU temperature",
        "已安装内存" => "Installed memory",
        "存储健康" => "Storage health",
        "设备节点" => "Device nodes",
        "PCI / USB" => "PCI / USB",
        "需 root" => "root required",
        "系统" => "System",
        "主机" => "Host",
        "主板" => "Board",
        "产品" => "Product",
        "BIOS 日期" => "BIOS date",
        "SMBIOS 不可用" => "SMBIOS unavailable",
        "SMBIOS 版本" => "SMBIOS version",
        "SMBIOS 内存" => "SMBIOS memory",
        "内存插槽" => "Memory slots",
        "已安装" => "Installed",
        "空槽位" => "empty slot",
        "CPU 核心聚合" => "CPU cores",
        "CPU 节点" => "CPU nodes",
        "USB 设备" => "USB devices",
        "USB 设备（libusb）" => "USB devices (libusb)",
        "USB 描述符" => "USB descriptor",
        "PCI 设备" => "PCI devices",
        "PCI 配置空间" => "PCI config space",
        "CPUID 深度" => "CPUID details",
        "指令集" => "Instruction set",
        "基本信息" => "Basic information",
        "缓存" => "Caches",
        "系统摘要" => "System summary",
        "传感器表" => "Sensor table",
        "详情" => "Details",
        "PCI 类代码" => "PCI class code",
        "PCIe 链路" => "PCIe link",
        "NVMe SMART" => "NVMe SMART",
        "NVMe 命名空间" => "NVMe namespace",
        "NVMe 健康（与控制器同源）" => "NVMe health (same controller)",
        "SATA 磁盘" => "SATA disk",
        "CAM/SCSI 磁盘" => "CAM/SCSI disk",
        "分区" => "Partitions",
        "协议栈" => "Protocol stack",
        "物理接口" => "Physical interface",
        "总线通道" => "Bus transport",
        "通信协议" => "Protocol",
        "GEOM 设备" => "GEOM device",
        "接口协议栈" => "Interface protocol stack",
        "SMART：已用寿命 ≤5% 绿 / ≤20% 黄 / >20% 红；NVMe 会自动读取并内联显示（需 root）" => {
            "SMART: wear ≤5% green / ≤20% yellow / >20% red; NVMe auto-read inline (root required)"
        }
        "SMART 不支持（控制器未报告 ATA SMART）" => {
            "SMART unavailable (controller did not report ATA SMART)"
        }
        "SMART 不支持或需要权限（root）" => "SMART unavailable or root required",
        "SMART 已启用，但未读到任何属性" => "SMART enabled, but no attributes readable",
        "SMART 未启用（可能需要在 BIOS/控制器中开启）" => {
            "SMART disabled (enable in BIOS/controller)"
        }
        "CSV 日志" => "CSV log",
        "保存 CSV 日志" => "Save CSV log",
        "CPU 核心温度 · 最近 60 秒" => "CPU core temperatures · last 60s",
        "CPU 核心 + AMD GPU 温度 · 最近 60 秒" => {
            "CPU cores + AMD GPU temperatures · last 60s"
        }
        "风扇 / 频率" => "Fans / frequency",
        "GPU 实时" => "GPU sensors",
        "GPU 实时 · AMDGPU" => "GPU sensors · AMDGPU",
        "CPU 频率" => "CPU frequency",
        "已用寿命" => "Wear level",
        "健康" => "Health",
        "正常" => "normal",
        "Bulk-Only Transport（老协议）；建议 UASP 硬盘盒" => {
            "Bulk-Only Transport (legacy); UASP enclosure recommended"
        }
        "PCIe 插槽（M.2/U.2/AIC 视主板）" => "PCIe slot (M.2/U.2/AIC depending on board)",
        "链路代际/宽度见 nvme 控制器 PCIe Link" => {
            "See nvme controller PCIe Link for generation/width"
        }
        "项" => "items",
        _ => return zh.to_owned(),
    };
    en.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tr_switches_language() {
        set_lang(Lang::Zh);
        assert_eq!(tr("电池", "Battery"), "电池");
        set_lang(Lang::En);
        assert_eq!(tr("电池", "Battery"), "Battery");
        set_lang(Lang::Zh);
    }
}
