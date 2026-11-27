//! 网络接口：两个 C 数组（接口 / 地址）→ `Vec<NetworkInterface>`。
//!
//! C 侧已把 getifaddrs 的 sockaddr 链表解析成扁平结构；Rust 绝不接触
//! `struct sockaddr` / `sockaddr_dl`。字符串同样归 C 数组所有，转换时 copy。

use core_sys::bindings;

use crate::error::{check, zero_detail, Error};
use crate::model::{IpFamily, NetworkAddress, NetworkInterface, NetworkStats};
use crate::util::str as cstr;

struct InterfaceArray {
    items: *mut bindings::hwinfo_net_interface_t,
    count: usize,
}

impl InterfaceArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_net_interface_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        // SAFETY: 输出参数为有效局部变量。
        let rc = unsafe {
            bindings::hwinfo_net_interfaces_enumerate(&mut items, &mut count, &mut detail)
        };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }

    fn as_slice(&self) -> &[bindings::hwinfo_net_interface_t] {
        if self.items.is_null() || self.count == 0 {
            return &[];
        }
        // SAFETY: C 分配了 count 个元素，Drop 前有效。
        unsafe { std::slice::from_raw_parts(self.items, self.count) }
    }
}

impl Drop for InterfaceArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_net_interfaces_free(self.items, self.count) };
    }
}

struct AddressArray {
    items: *mut bindings::hwinfo_net_address_t,
    count: usize,
}

impl AddressArray {
    fn enumerate() -> Result<Self, Error> {
        let mut items: *mut bindings::hwinfo_net_address_t = std::ptr::null_mut();
        let mut count: usize = 0;
        let mut detail = zero_detail();
        // SAFETY: 输出参数为有效局部变量。
        let rc = unsafe {
            bindings::hwinfo_net_addresses_enumerate(&mut items, &mut count, &mut detail)
        };
        unsafe { check(rc, &detail)? };
        Ok(Self { items, count })
    }

    fn as_slice(&self) -> &[bindings::hwinfo_net_address_t] {
        if self.items.is_null() || self.count == 0 {
            return &[];
        }
        // SAFETY: C 分配了 count 个元素，Drop 前有效。
        unsafe { std::slice::from_raw_parts(self.items, self.count) }
    }
}

impl Drop for AddressArray {
    fn drop(&mut self) {
        // SAFETY: 唯一释放点。
        unsafe { bindings::hwinfo_net_addresses_free(self.items, self.count) };
    }
}

fn copy_optional(raw: bindings::hwinfo_str_t) -> Option<String> {
    // SAFETY: 调用方保证 raw 指向的 C 字符串在本次调用期间有效。
    unsafe { cstr::borrowed(raw) }
        .filter(|text| !text.is_empty())
        .map(str::to_owned)
}

/// 枚举网络接口（静态信息 + if_data 统计），并把 IP 地址按接口名归并进去。
pub(crate) fn enumerate() -> Result<Vec<NetworkInterface>, Error> {
    let interfaces = InterfaceArray::enumerate()?;
    let addresses = AddressArray::enumerate()?;

    let mut list: Vec<NetworkInterface> = Vec::with_capacity(interfaces.count);
    for item in interfaces.as_slice() {
        let Some(name) = copy_optional(item.name) else {
            continue;
        };
        list.push(NetworkInterface {
            name,
            mac: copy_optional(item.mac),
            mtu: item.mtu,
            up: item.up != 0,
            running: item.running != 0,
            stats: NetworkStats {
                rx_bytes: item.rx_bytes,
                tx_bytes: item.tx_bytes,
                rx_packets: item.rx_packets,
                tx_packets: item.tx_packets,
                rx_errors: item.rx_errors,
                tx_errors: item.tx_errors,
            },
            addresses: Vec::new(),
        });
    }

    for item in addresses.as_slice() {
        let Some(ifname) = copy_optional(item.ifname) else {
            continue;
        };
        let Some(address) = copy_optional(item.address) else {
            continue;
        };
        let family = if item.family == 6 {
            IpFamily::V6
        } else {
            IpFamily::V4
        };
        if let Some(interface) = list.iter_mut().find(|iface| iface.name == ifname) {
            interface.addresses.push(NetworkAddress {
                address,
                family,
                prefix_len: item.prefix_len,
            });
        }
    }
    Ok(list)
}
