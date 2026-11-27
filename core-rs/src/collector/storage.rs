//! 存储采集：从设备树发现磁盘（动态），再按需读 ATA/SAT SMART。

use crate::error::Error;
use crate::model::{StorageDevice, StorageSmart};

/// 单独读取某个磁盘的 SMART（供测试/CLI 深度使用）。
pub fn read_smart(name: &str) -> Result<StorageSmart, Error> {
    crate::ffi::storage::read_smart(name)
}

/// 从 `kern.disks` 枚举 + 可选的 ATA/SAT SMART。
pub fn collect() -> Vec<StorageDevice> {
    let disks = crate::ffi::storage::enumerate().unwrap_or_default();
    let mut out = Vec::with_capacity(disks.len());
    for name in disks {
        let driver = driver_for(&name);
        let (smart, smart_note) = match driver {
            Some("ada") | Some("da") => match read_smart(&name) {
                Ok(smart) => (Some(smart), None),
                Err(err) => (None, Some(err.to_string())),
            },
            Some("nda") => (
                None,
                Some("NVMe 盘 SMART 见 NVMe 页（M3），不走 ATA SMART".to_owned()),
            ),
            _ => (None, Some("非 ATA/SCSI 磁盘，跳过 SMART".to_owned())),
        };
        out.push(StorageDevice {
            name,
            driver: driver.map(str::to_owned),
            smart,
            smart_note,
        });
    }
    out
}

fn driver_for(name: &str) -> Option<&'static str> {
    ["ada", "nda", "cd", "da"]
        .into_iter()
        .find(|prefix| name.starts_with(prefix))
}
