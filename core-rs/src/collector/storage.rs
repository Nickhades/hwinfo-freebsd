//! 存储采集：`kern.disks` 磁盘 + libgeom 分区拓扑 + ATA/SAT SMART。

use crate::error::Error;
use crate::i18n::tr;
use crate::model::{StorageDevice, StorageInterface, StoragePartition, StorageSmart};

/// 单独读取某个磁盘的 SMART（供测试/CLI 深度使用）。
pub fn read_smart(name: &str) -> Result<StorageSmart, Error> {
    crate::ffi::storage::read_smart(name)
}

fn smart_note(err: &Error, name: &str, interface: Option<&StorageInterface>) -> String {
    if err.is_perm() {
        return tr(
            "SMART 需要 root 权限（sudo 运行可见）",
            "SMART requires root (run with sudo)",
        )
        .to_owned();
    }
    if !err.is_unsupported() {
        return err.to_string();
    }
    if name.starts_with("da") {
        if let Some(interface) = interface {
            match interface.protocol.as_deref() {
                Some("BOT") => return tr("该 USB 盘走 BOT 桥接，通常不透传 ATA SMART；换 UASP 硬盘盒或直连 SATA 才能读取", "USB BOT bridge: ATA SMART is usually not passed through; use UASP or direct SATA").to_owned(),
                Some("UASP") => return tr("USB UASP 桥接盘未透传 ATA SMART；需支持 SAT 透传的硬盘盒", "USB UASP bridge does not pass ATA SMART; use a SAT-capable enclosure").to_owned(),
                Some("USB Mass Storage") => return tr("USB 桥接盘未提供 ATA SMART 透传", "USB bridge does not expose ATA SMART").to_owned(),
                _ => {}
            }
            if interface.transport.as_deref() == Some("USB") {
                return tr(
                    "USB 桥接盘未提供 ATA SMART 透传",
                    "USB bridge does not expose ATA SMART",
                )
                .to_owned();
            }
        }
        return tr(
            "ATA/SAT SMART 不可用（SAS/SCSI 盘需 SCSI 日志页）",
            "ATA/SAT SMART unavailable (SAS/SCSI needs SCSI log pages)",
        )
        .to_owned();
    }
    if name.starts_with("ada") {
        tr(
            "ATA SMART 不可用（控制器/固件未报告）",
            "ATA SMART unavailable (controller/firmware did not report)",
        )
        .to_owned()
    } else {
        tr(
            "ATA/SAT SMART 不可用（不支持该盘型）",
            "ATA/SAT SMART unavailable for this disk type",
        )
        .to_owned()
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
        let interface = disk.interface;
        let driver = driver_for(&name);
        let (smart, smart_note) = match driver {
            Some("ada") | Some("da") => match read_smart(&name) {
                Ok(smart) => (Some(smart), None),
                Err(err) => (None, Some(smart_note(&err, &name, interface.as_ref()))),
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
            interface,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::StorageInterface;

    fn usb(protocol: &str) -> StorageInterface {
        StorageInterface {
            physical: Some("USB-A / Type-C".to_owned()),
            transport: Some("USB".to_owned()),
            protocol: Some(protocol.to_owned()),
            note: None,
            source: None,
        }
    }

    #[test]
    fn usb_bridge_smart_note_is_protocol_specific() {
        // 非 unsupported 错误原样返回；这里用 unsupported 构造真实路径。
        let unsupported = || {
            Error::C(crate::error::CError {
                code: crate::error::ErrorCode::Unsupported,
                sys_errno: 0,
                message: None,
            })
        };
        let bot = smart_note(&unsupported(), "da0", Some(&usb("BOT")));
        let uasp = smart_note(&unsupported(), "da0", Some(&usb("UASP")));
        assert!(bot.contains("BOT"), "{bot}");
        assert!(!bot.contains("NVMe"), "{bot}");
        assert!(uasp.contains("UASP"), "{uasp}");
        assert!(!uasp.contains("NVMe"), "{uasp}");
    }
}
