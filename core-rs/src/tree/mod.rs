//! 设备树安全封装：内核设备树 → Rust 借用视图 / owned 深拷贝。
//!
//! 并发模型（SSOT §2.2）：
//! 主线程 `DeviceTree::walk()` 内逐设备 `OwnedDevice::clone_from()`（深拷贝），
//! 遍历返回后 devinfo 快照已释放，owned 数据可安全分发给工作线程。

mod device;
mod owned;
mod walk;

pub use device::{Device, DeviceClass};
pub use owned::OwnedDevice;
pub use walk::DeviceTree;
