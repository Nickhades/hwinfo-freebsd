//! M5 冒烟测试：SMBIOS（kenv 摘要 + /dev/mem 全表）。
//!
//! - 统一断言 kenv 摘要与模型一致；
//! - root：全表解析成功、Type 17 至少一根已安装内存，且总容量与 kenv 的
//!   `smbios.memory.enabled`（KB）一致；
//! - 非 root：降级为 kenv 摘要，内存列表为空且 note 提示需要 root。
//!
//! root 分支：`cargo test -p core-rs --test m5_smoke --no-run` 后用 `sudo` 跑二进制。

use std::fs::OpenOptions;
use std::process::Command;

use core_rs::collector;
use core_rs::model::{HardwareModel, SmbiosInfo};
use core_rs::tree::DeviceTree;

fn collect_model() -> HardwareModel {
    let tree = DeviceTree::new().expect("ABI 校验失败");
    collector::collect(&tree).expect("采集失败")
}

fn smbios(model: &HardwareModel) -> &SmbiosInfo {
    model.smbios.as_ref().expect("模型里没有 SMBIOS 信息")
}

/// /dev/mem 可读即 root。
fn is_root() -> bool {
    OpenOptions::new().read(true).open("/dev/mem").is_ok()
}

/// 读 kenv 变量（无权限差异，root/非 root 都可读）。
fn kenv(name: &str) -> Option<String> {
    let output = Command::new("kenv").arg(name).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    (!text.is_empty()).then_some(text)
}

#[test]
fn summary_matches_kenv() {
    let model = collect_model();
    let info = smbios(&model);

    assert_eq!(
        info.system.manufacturer.as_deref(),
        kenv("smbios.system.maker").as_deref(),
        "system.manufacturer 与 kenv 不一致"
    );
    assert_eq!(
        info.system.product.as_deref(),
        kenv("smbios.system.product").as_deref(),
        "system.product 与 kenv 不一致"
    );
    assert_eq!(
        info.bios.vendor.as_deref(),
        kenv("smbios.bios.vendor").as_deref(),
        "bios.vendor 与 kenv 不一致"
    );
    assert_eq!(
        info.bios.date.as_deref(),
        kenv("smbios.bios.reldate").as_deref(),
        "bios.date 与 kenv 不一致"
    );
    assert_eq!(
        info.board.manufacturer.as_deref(),
        kenv("smbios.planar.maker").as_deref(),
        "board.manufacturer 与 kenv 不一致"
    );
    assert_eq!(
        info.board.product.as_deref(),
        kenv("smbios.planar.product").as_deref(),
        "board.product 与 kenv 不一致"
    );
}

#[test]
fn full_table_and_memory_when_root() {
    if !is_root() {
        eprintln!("skip: 需要 root（用 sudo 跑测试二进制）");
        return;
    }
    let model = collect_model();
    let info = smbios(&model);

    assert!(info.full_parsed, "root 下应完成 /dev/mem 全表解析");
    assert_eq!(info.entry_point_type, 3, "本机应为 v3 entry point");
    assert_eq!(info.table_major, 3, "表版本 major 应为 3");
    assert!(info.note.is_none(), "root 下不应有降级提示");

    let installed: Vec<_> = info.memory.iter().filter(|m| m.installed).collect();
    assert!(!installed.is_empty(), "Type 17 应至少有一根已安装内存");
    for memory in &installed {
        assert!(
            memory.size_bytes >= 1024 * 1024 * 1024,
            "内存容量异常：{}",
            memory.size_bytes
        );
        assert!(
            (800..=12800).contains(&memory.speed_mts),
            "内存频率异常：{} MT/s",
            memory.speed_mts
        );
        assert_ne!(memory.type_name(), "Unsupported", "内存类型无法识别");
    }
    let total: u64 = installed.iter().map(|m| m.size_bytes).sum();
    if let Some(kb) = kenv("smbios.memory.enabled").and_then(|v| v.parse::<u64>().ok()) {
        assert_eq!(
            total,
            kb * 1024,
            "Type 17 总容量与 kenv smbios.memory.enabled 不一致"
        );
    }
    eprintln!(
        "m5_smoke: table={}.{} entry=v{} slots={} installed={} total={} bytes; \
         sample={:?} {} @ {} MT/s",
        info.table_major,
        info.table_minor,
        info.entry_point_type,
        info.memory.len(),
        installed.len(),
        total,
        installed[0].locator,
        installed[0].manufacturer.as_deref().unwrap_or("-"),
        installed[0].speed_mts,
    );
}

#[test]
fn non_root_degrades_to_summary() {
    if is_root() {
        return;
    }
    let model = collect_model();
    let info = smbios(&model);

    assert!(!info.full_parsed, "非 root 不应完成全表解析");
    assert!(info.memory.is_empty(), "非 root 内存列表应为空");
    assert!(
        info.note.as_deref().unwrap_or("").contains("root"),
        "降级提示缺少 root 字样：{:?}",
        info.note
    );
    assert!(
        info.system.manufacturer.is_some(),
        "非 root 也应拿到 kenv 摘要"
    );
}
