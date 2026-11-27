//! SMBIOS：C 扁平结构 + 内存数组 → 模型。非 root 时保留 kenv 摘要并注明降级。

use std::ffi::CStr;

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{SmbiosBios, SmbiosBoard, SmbiosInfo, SmbiosMemory, SmbiosSystem};

fn c_array_to_option<const N: usize>(array: &[std::os::raw::c_char; N]) -> Option<String> {
    if array[0] == 0 {
        return None;
    }
    // SAFETY: C 侧保证数组以 NUL 结尾，且数组在本次调用期间有效。
    let text = unsafe { CStr::from_ptr(array.as_ptr()) }
        .to_string_lossy()
        .into_owned();
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// C 内存数组的 RAII 句柄（结构体内无指针，只需 free 数组本身）。
struct MemoryArray {
    items: *mut bindings::hwinfo_smbios_memory_t,
    count: usize,
}

impl MemoryArray {
    fn as_slice(&self) -> &[bindings::hwinfo_smbios_memory_t] {
        if self.items.is_null() || self.count == 0 {
            return &[];
        }
        // SAFETY: C 分配了 count 个元素，Drop 前有效。
        unsafe { std::slice::from_raw_parts(self.items, self.count) }
    }
}

impl Drop for MemoryArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_smbios_memory_free(self.items, self.count) };
    }
}

fn memory_from_raw(raw: &bindings::hwinfo_smbios_memory_t) -> SmbiosMemory {
    SmbiosMemory {
        locator: c_array_to_option(&raw.locator),
        manufacturer: c_array_to_option(&raw.manufacturer),
        serial: c_array_to_option(&raw.serial),
        size_bytes: raw.size_bytes,
        speed_mts: raw.speed_mts,
        memory_type_raw: raw.type_,
        installed: raw.installed != 0,
    }
}

/// 读取 SMBIOS（摘要 + 可选全表）。
pub(crate) fn read() -> Result<SmbiosInfo, Error> {
    // SAFETY: 输出结构只含整数，全零合法。
    let mut raw: bindings::hwinfo_smbios_info_t = unsafe { std::mem::zeroed() };
    let mut memories: *mut bindings::hwinfo_smbios_memory_t = std::ptr::null_mut();
    let mut memory_count: usize = 0;
    let mut detail = zero_detail();
    let rc = unsafe {
        bindings::hwinfo_smbios_read(&mut raw, &mut memories, &mut memory_count, &mut detail)
    };
    unsafe { check(rc, &detail)? };

    let array = MemoryArray {
        items: memories,
        count: memory_count,
    };
    let memory: Vec<SmbiosMemory> = array.as_slice().iter().map(memory_from_raw).collect();

    let note = if raw.full_parsed == 0 {
        Some(
            if raw.full_error_code == bindings::hwinfo_error_t_HWINFO_ERR_PERM {
                "SMBIOS 全表解析需要 root（内存条信息不可见，仅 kenv 摘要）".to_owned()
            } else {
                "SMBIOS 全表解析失败（仅 kenv 摘要）".to_owned()
            },
        )
    } else {
        None
    };
    Ok(SmbiosInfo {
        bios: SmbiosBios {
            vendor: c_array_to_option(&raw.bios.vendor),
            version: c_array_to_option(&raw.bios.version),
            date: c_array_to_option(&raw.bios.date),
        },
        system: SmbiosSystem {
            manufacturer: c_array_to_option(&raw.system.manufacturer),
            product: c_array_to_option(&raw.system.product),
            serial: c_array_to_option(&raw.system.serial),
        },
        board: SmbiosBoard {
            manufacturer: c_array_to_option(&raw.board.manufacturer),
            product: c_array_to_option(&raw.board.product),
        },
        table_major: raw.table_major,
        table_minor: raw.table_minor,
        entry_point_type: raw.entry_point_type,
        full_parsed: raw.full_parsed != 0,
        memory,
        note,
    })
}
