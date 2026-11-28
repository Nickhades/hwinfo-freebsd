//! C↔Rust 数组/结构所有权边界。
//!
//! 这些模块是 `unsafe` 的集中地之一（与 `util/str.rs`、`tree/` 并列）：
//! C 侧 malloc 数组 + 配套 free，Rust 侧一次性拷贝成模型后由 RAII 释放。
//! 上层（collector/CLI）永远看不到裸指针。

pub(crate) mod battery;
pub(crate) mod cpu;
pub(crate) mod cpu_load;
pub(crate) mod gpu;
pub(crate) mod net;
pub(crate) mod nvme;
pub(crate) mod pci;
pub(crate) mod sensors;
pub(crate) mod smbios;
pub(crate) mod storage;
pub(crate) mod usb;
