# FreeBSD HWINFO System

在 **FreeBSD 15.2** 上原生采集硬件信息：设备树全节点 + 传感器 + SMBIOS + NVMe SMART 等，
输出结构化硬件属性矩阵；**C 核心碰硬件 + Rust 安全封装**，提供 CLI 与 GTK4 GUI（浅/暗双主题）。

## 当前状态

**W1 + M2 + M3 + M5 已完成**：FFI 契约（ABI v1：设备树 + 传感器/网络数组 + PCI/NVMe 精简结构 +
SMBIOS 扁平结构）、`core-sys`、`core-c`（树 / 传感器 / 网络 / PCI / NVMe / SMBIOS）、`core-rs` 安全封装、
CLI（text/json，SMBIOS 面板置顶 + `== DEEP ==`），20 项测试全绿。
下一步：**M6 GUI（GTK4 双主题）**，M4 USB 延后与 GUI 热插拔一起做。

## 文档

| 文档 | 说明 |
| :--- | :--- |
| [项目清单.txt](项目清单.txt) | **规格书 / 唯一事实来源（SSOT）** |
| [AGENTS.md](AGENTS.md) | 开发执行清单 + 本机环境事实与已证实的坑 |
| [目录结构.png](目录结构.png) | 目录结构图 |

## 构建

依赖：FreeBSD 15.2、clang、pkgconf、Rust（rustup）；GUI 阶段另需 GTK4；bindgen 需要 libclang。

```sh
# 本机 libclang 位于 /usr/local/llvm19/lib，已通过 .cargo/config.toml 注入 LIBCLANG_PATH
cargo build
cargo test --workspace
cargo run -p cli -- --stats          # 分类统计
cargo run -p cli -- --format json    # 完整 JSON（devices + sensors + networks）
```

## 许可证与合规

- 本项目：BSD 2-Clause，见 [LICENSE](LICENSE)。
- 链接依赖禁止 GPL：不得链接 `libpci`（pciutils, GPL-2.0-or-later）、`dmidecode`（GPL）、
  上游 `libusb-1.0`（LGPL）；PCI 配置空间走 `/dev/pci` ioctl，USB 走 FreeBSD base `-lusb`（BSD-2-Clause）。
- 第三方依赖许可矩阵见规格书 §10。
