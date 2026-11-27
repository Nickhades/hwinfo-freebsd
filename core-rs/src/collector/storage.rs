//! 存储采集：`kern.disks` 磁盘 + libgeom 分区拓扑 + ATA/SAT SMART。

use crate::error::Error;
use crate::model::{StorageDevice, StoragePartition, StorageSmart};

/// 单独读取某个磁盘的 SMART（供测试/CLI 深度使用）。
pub fn read_smart(name: &str) -> Result<StorageSmart, Error> {
    crate::ffi::storage::read_smart(name)
}

fn smart_note(err: &Error) -> String {
    if err.is_perm() {
        "SMART 需要 root 权限（sudo 运行可见）".to_owned()
    } else if err.is_unsupported() {
        "SMART 不受支持（NVMe/控制器未启用或需 SAT 桥接）".to_owned()
    } else {
        err.to_string()
    }
}

fn driver_for(name: &str) -> Option<&'static str> {
    ["ada", "nda", "cd", "da"]
        .into_iter()
        .find(|prefix| name.starts_with(prefix))
}

/// 把 GEOM providers 挂到对应磁盘下（磁盘来自 kern.disks）。
fn attach_partitions(
    disk: &str,
    providers: &[StoragePartition],
) -> (Option<u64>, Vec<StoragePartition>) {
    let size = providers
        .iter()
        .find(|provider| provider.name == disk && provider.class_name == "DISK")
        .map(|provider| provider.size_bytes);
    let mut partitions: Vec<StoragePartition> = providers
        .iter()
        .filter(|provider| {
            provider.is_partition
                && provider.class_name == "PART"
                && provider.parent.as_deref() == Some(disk)
        })
        .cloned()
        .collect();
    for partition in &mut partitions {
        partition.label = providers
            .iter()
            .find(|label| {
                label.class_name == "LABEL"
                    && label.parent.as_deref() == Some(partition.name.as_str())
            })
            .map(|label| label.name.clone());
    }
    (size, partitions)
}

/// 从 `kern.disks` 枚举磁盘 + GEOM 分区 + 可选的 ATA/SAT SMART。
pub fn collect() -> Vec<StorageDevice> {
    let disks = crate::ffi::storage::enumerate().unwrap_or_default();
    let providers = crate::ffi::storage::providers().unwrap_or_default();
    let mut out = Vec::with_capacity(disks.len());
    for disk in disks {
        let name = disk.name;
        let driver = driver_for(&name);
        let (smart, smart_note) = match driver {
            Some("ada") | Some("da") => match read_smart(&name) {
                Ok(smart) => (Some(smart), None),
                Err(err) => (None, Some(smart_note(&err))),
            },
            Some("nda") => (
                None,
                Some("NVMe 盘 SMART 见 NVMe 页（M3），不走 ATA SMART".to_owned()),
            ),
            _ => (None, Some("非 ATA/SCSI 磁盘，跳过 SMART".to_owned())),
        };
        let (size_bytes, partitions) = attach_partitions(&name, &providers);
        out.push(StorageDevice {
            name,
            driver: driver.map(str::to_owned),
            size_bytes,
            partitions,
            smart,
            smart_note,
            interface: disk.interface,
        });
    }
    out
}
