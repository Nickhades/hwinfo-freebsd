# FreeBSD HWINFO System

在 **FreeBSD 15.2** 上原生采集硬件信息：设备树全节点 + 传感器 + SMBIOS + NVMe SMART 等，
输出结构化硬件属性矩阵；**C 核心碰硬件 + Rust 安全封装**，提供 CLI 与 GTK4 GUI（浅/暗双主题）。

## 当前状态

**W1 + M2 + M3 + M5 + M6 + M7 已完成**：FFI 契约（ABI v1：设备树 + 传感器/网络/PCI/NVMe/SMBIOS/USB/存储）、
`core-sys`、`core-c`（树 / 传感器 / 网络 / PCI / NVMe / SMBIOS / USB / CAM SMART）、`core-rs` 安全封装、
CLI（text/json，SMBIOS 置顶 + STORAGE/USB + `== DEEP ==`）、GTK4 GUI（ColumnView 虚拟化 +
按需深度加载 + 浅/暗双主题 + SVG 图标 + 刷新），25 项测试全绿。
剩余：真机 ATA SMART 验证（本机只有 NVMe）、GEOM 拓扑、GUI 细节控件。

GUI 截图：[浅色](docs/screenshots/gui-light.png) / [暗色](docs/screenshots/gui-dark.png)。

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
cargo build                          # 默认成员：core-sys/core-rs/cli（GUI 需显式构建）
cargo test --workspace
cargo run -p cli -- --stats          # 分类统计
cargo run -p cli -- --format json    # 完整 JSON（devices + sensors + networks + usb_devices + storage）

# GTK4 GUI（需要 gtk4 开发包；本机 4.22.5）
cargo build -p gui
cargo run -p gui                     # 浅色启动
HWINFO_THEME=dark cargo run -p gui   # 暗色启动
```

GUI 交互：左侧设备树（`ColumnView` 虚拟化），点击 PCI 设备才在后台按需读取配置空间/NVMe SMART
（非 root 显示黄色降级提示条）；右侧总览含半环温度仪表卡（2s 实时刷新）、SMBIOS/传感器/网络/统计；
状态栏显示“全量模式”或“受限模式（缺失 N 项）”，点击提示如何用 `sudo` 获取完整深度；
右上“系统”回到总览；刷新按钮重新采集；5s 热插拔侦测（设备数变化自动重采）。

## 许可证与合规

- 本项目：BSD 2-Clause，见 [LICENSE](LICENSE)。
- 链接依赖禁止 GPL：不得链接 `libpci`（pciutils, GPL-2.0-or-later）、`dmidecode`（GPL）、
  上游 `libusb-1.0`（LGPL）；PCI 配置空间走 `/dev/pci` ioctl，USB 走 FreeBSD base `-lusb`（BSD-2-Clause）。
- 第三方依赖许可矩阵见规格书 §10。
