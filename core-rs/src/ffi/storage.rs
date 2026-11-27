//! ATA/SAT SMART：C 扁平结构 → 模型。

use std::ffi::CString;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{StorageInterface, StorageSmart};

fn opt_u32(value: u32) -> Option<u32> {
    (value != u32::MAX).then_some(value)
}

/// 读取指定磁盘的 SMART（设备名如 "ada0"/"da0"，不含 /dev/）。
pub(crate) fn read_smart(name: &str) -> Result<StorageSmart, Error> {
    let device = CString::new(name).map_err(|_| Error::NotFound(name.to_owned()))?;
    // SAFETY: 输出结构只含整数，全零合法。
    let mut raw: bindings::hwinfo_storage_smart_t = unsafe { std::mem::zeroed() };
    let mut detail = zero_detail();
    let rc = unsafe { bindings::hwinfo_storage_read_smart(device.as_ptr(), &mut raw, &mut detail) };
    unsafe { check(rc, &detail)? };
    Ok(StorageSmart {
        supported: raw.supported != 0,
        enabled: raw.enabled != 0,
        temperature_celsius: (raw.has_temperature != 0).then_some(raw.temperature_celsius),
        power_on_hours: opt_u32(raw.power_on_hours),
        reallocated_sectors: opt_u32(raw.reallocated_sectors),
        pending_sectors: opt_u32(raw.pending_sectors),
        uncorrectable_sectors: opt_u32(raw.uncorrectable_sectors),
        crc_errors: opt_u32(raw.crc_errors),
        wear_leveling: opt_u32(raw.wear_leveling),
    })
}

/// C 磁盘数组 RAII。
struct DiskArray {
    items: *mut bindings::hwinfo_storage_disk_t,
    count: usize,
}

impl DiskArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_storage_disk_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        let rc = unsafe { bindings::hwinfo_storage_enumerate(&mut items, &mut count, &mut detail) };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }
}

impl Drop for DiskArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_storage_free(self.items, self.count) };
    }
}

/// 一个磁盘的身份 + 协议栈信息。
pub(crate) struct DiskInfo {
    pub name: String,
    pub interface: Option<StorageInterface>,
}

/// 枚举磁盘（sysctl kern.disks + C 侧 best-effort 协议字段）。
pub(crate) fn enumerate() -> Result<Vec<DiskInfo>, Error> {
    let array = DiskArray::enumerate()?;
    let mut names = Vec::with_capacity(array.count);
    if array.items.is_null() || array.count == 0 {
        return Ok(names);
    }
    // SAFETY: C 分配了 count 个元素，Drop 前有效。
    let slice = unsafe { std::slice::from_raw_parts(array.items, array.count) };
    for item in slice {
        // SAFETY: C 侧保证 NUL 结尾。
        let name = unsafe { std::ffi::CStr::from_ptr(item.name.as_ptr()) }
            .to_string_lossy()
            .into_owned();
        if name.is_empty() {
            continue;
        }
        let physical = c_array_name(&item.physical);
        let transport = c_array_name(&item.transport);
        let protocol = c_array_name(&item.protocol);
        let note = c_array_name(&item.protocol_note);
        let source = c_array_name(&item.protocol_source);
        let interface = if physical.is_none()
            && transport.is_none()
            && protocol.is_none()
            && note.is_none()
            && source.is_none()
        {
            None
        } else {
            Some(StorageInterface {
                physical,
                transport,
                protocol,
                note,
                source,
            })
        };
        names.push(DiskInfo { name, interface });
    }
    Ok(names)
}

/// GEOM provider（分区/标签）数组 RAII。
struct ProviderArray {
    items: *mut bindings::hwinfo_storage_provider_t,
    count: usize,
}

impl ProviderArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_storage_provider_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        let rc = unsafe {
            bindings::hwinfo_storage_enumerate_providers(&mut items, &mut count, &mut detail)
        };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }
}

impl Drop for ProviderArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_storage_providers_free(self.items, self.count) };
    }
}

fn c_array_name<const N: usize>(array: &[std::os::raw::c_char; N]) -> Option<String> {
    if array[0] == 0 {
        return None;
    }
    let text = unsafe { std::ffi::CStr::from_ptr(array.as_ptr()) }
        .to_string_lossy()
        .trim()
        .to_owned();
    (!text.is_empty()).then_some(text)
}

/// 枚举 GEOM providers（磁盘/分区/标签）。
pub(crate) fn providers() -> Result<Vec<crate::model::StoragePartition>, Error> {
    let array = ProviderArray::enumerate()?;
    if array.items.is_null() || array.count == 0 {
        return Ok(Vec::new());
    }
    let slice = unsafe { std::slice::from_raw_parts(array.items, array.count) };
    Ok(slice
        .iter()
        .map(|raw| crate::model::StoragePartition {
            name: c_array_name(&raw.name).unwrap_or_default(),
            parent: c_array_name(&raw.parent),
            class_name: c_array_name(&raw.class_name).unwrap_or_else(|| "UNKNOWN".to_owned()),
            size_bytes: raw.size_bytes,
            sectorsize: raw.sectorsize,
            is_partition: raw.is_partition != 0,
            label: None,
        })
        .collect())
}
