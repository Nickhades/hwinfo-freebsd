# FreeBSD HWINFO System

[**中文**](README.md) | [English](README.en.md)

作者 / Author：**Nickhades** — <https://github.com/Nickhades/>

在 **FreeBSD 15.2** 上原生采集硬件信息：设备树全节点、PCI/USB 类名、传感器、网络、NVMe SMART、
SMBIOS、GEOM 存储拓扑/分区，输出结构化硬件属性矩阵。**C 核心碰硬件 + Rust 安全封装**，
CLI 与 GTK4 GUI（浅/暗双主题）共用同一个 `HardwareModel`。

![GUI 概览（浅色）](docs/screenshots/gui-light.png)
![GUI 传感器（16 核叠图 + 频率长条）](docs/screenshots/gui-sensors.png)
![GUI CPUID 深度](docs/screenshots/gui-cpuid.png)
![GUI 设备拓扑树](docs/screenshots/gui-devices.png)
![GUI 存储健康](docs/screenshots/gui-storage.png)

## 特性

- **设备树**：libdevinfo 全树（本机约 340 设备）+ PCI/USB/CPU 分类；PCI Class Code 映射为
  人类可读名称（Host bridge / VGA compatible controller / NVM Express controller …）。
- **传感器**：`sysctl` 全树动态枚举（温度/风扇/电压/频率），GUI 1s 刷新；CPU 16 核温度叠图 +
  风扇/频率长条。
- **网络**：`getifaddrs` 接口、地址、MAC、MTU、统计。
- **CPU 深度**：`raw-cpuid` 读厂商/品牌/family/model/stepping/指令集/L1–L3 缓存；
  微码 revision 走 `cpuctl` MSR 0x8B（root），不做型号表硬编码。
- **NVMe**：Identify Controller/Namespace + SMART 健康页（root）。
- **SMBIOS**：非 root 读 kenv 摘要；root 读 `/dev/mem` 全表（Type 0/1/2/17，DDR5 容量/频率）。
- **USB**：libusb20 枚举（VID/PID/class/speed/字符串）+ 与设备树节点四元交叉匹配（root）。
- **存储协议栈**：`kern.disks` + GEOM 拓扑 + ATA/SAT SMART；每块盘自动判定
  **物理接口 / 总线通道 / 通信协议**（NVMe+PCIe、SATA+AHCI、USB Mass Storage+BOT/UASP），
  多 USB 盘用 `/dev/daN` 的 `DIOCGIDENT` 对 `dev.umass.N.%pnpinfo` 的 `sernum` 精确匹配；
  协议旁标注来源（`umass-serial` / `盘名推断`），NVMe 关联真实 PCIe Gen/宽度，BOT 黄色降速提示。
- **降级可视化**：`depth`/`depth_note` 全链路；非 root 状态栏显示“受限模式（缺失 N 项）”，
  详情顶部黄色告警、点击状态栏 Popover 提示如何用 `sudo` 获取完整深度信息。
- **电池健康（v3.5）**：ACPI `_BIX/_BST` 直接读设计容量/满充容量/循环次数
  （健康度 88.9% · 286 次循环），概览卡 + 状态栏电量提示；传感器页新增 5 分钟
  电量趋势图（1s 采样），无电池设备不显示。
- **GPU 实时（v3.5）**：AMDGPU 经 libdrm 读温度/负载/频率/显存，概览和传感器页
  实时卡片；GPU 温度作为独立紫色序列叠加到 60s 大图，读不到时不画线；
  `vgapci1` 树行 `[温度 | 负载]` 徽标每 1s 原位更新，不重建树、不丢展开状态。
  NVIDIA 先检测 `/dev/nvidiactl` 是否存在，并优先执行 `nvidia-smi`（700ms 严格超时），
  无驱动时明确显示“传感器不可用”，不伪造数据。
- **UI v5（v3.6 开发中）**：设备页实时搜索（名称/描述/驱动/PNP ID），统一 SVG 线框图标，
  子节点虚线层级；传感器 60s 图支持悬浮十字准星 + 全序列 Tooltip；传感器行图钉可 Pin 到
  概览“自定义监控”，复用 1s 数据流并写入 `config.ini`。
- **HWiNFO 风格摘要（v5.3）**：默认“摘要”Tab 用 Frame + Grid 卡片矩阵并排展示
  CPU / 主板 / GPU / 内存 / 存储 / 网络 / USB / 传感器 / 健康；传感器页新增
  名称/当前/最小/最大/平均 + 4px 进度条表格，详情按“基本信息/CPUID/缓存/PCI/NVMe”分组 Frame。
- **逐核 CPU 负载（v5.4）**：C 侧 `kern.cp_times` 差分（互斥锁、首帧无效、tick 回绕处理），
  Rust safe 封装 + `cpu_loads` JSON；GUI 16 核固定行 Grid，1s 更新 ProgressBar 与
  min/max/avg，不重建控件；逐核负载默认收进 Expander。
- **温度聚合（v5.4.1）**：图表从 16 条线改为 CPU 均温 + CPU 最高 + GPU 三序列，
  min/max 用半透明背景带；传感器表把 16 核合并为 `CPU 核心组 (16)` 一行，
  移除表内重复的 CPU 频率行。
- **折叠持久化（v5.5）**：CPU 核心组 / 逐核负载使用 `gtk::Expander` 默认折叠；
  展开状态写入 `config.ini` 的 `core_group_expanded` / `load_group_expanded`，
  重启保持；聚合纯函数 `aggregate_core_temps` 覆盖空数组/全同值/离群三种单测。
- **离群保护（v5.5.1）**：均匀判定使用 `EPS=0.1`；离群核超过半数时自动退回
  `min~max` 区间带，不逐个点名；首帧无数据时显示 `CPU 核心组 · --°C`。
- **诊断 ZIP（v5.6）**：顶栏导出 `hwinfo_diag_*.zip`，包含摘要/topology JSON/
  最近 300 个采样 CSV/config/metadata；默认脱敏序列号、MAC 保留 OUI，
  可勾选“包含原始序列号”；ZIP 在后台线程生成。
- **峰值/谷值 Tooltip（v5.6）**：图表悬浮时间点旁增加近 30s 峰值/谷值；
  暂停刷新时曲线 buffer 不推进，游标查询的就是冻结数据。
- **高密度详情（v5.0）**：CPU/PCI/NVMe 详情改为 2–3 列 `gtk::Grid`，key 浅灰、
  value 可选择加粗；底部全局状态栏常驻 CPU/GPU/内存/电池/REC 心跳。
- **CSV 日志（v3.6）**：顶栏红色录制按钮 → 选择路径 → 后台线程每秒写
  `Timestamp,CPU_Avg_Temp,GPU_Temp,GPU_Load,VRAM_Used,Battery_Pct,Power_Draw`；
  顶栏显示 `REC 00:12:34`，写失败回状态栏提示。
- **报告导出**：顶栏一键保存完整 JSON 或 HWiNFO 风格文本（论坛求助）。
- **热插拔**：devd `/var/run/devd.seqpacket.pipe` 事件驱动（250ms 防抖），socket 不可用时
  才回退 15s 轮询。
- **GUI（v3 总线拓扑）**：顶部 Tab（概览 / 传感器 / 设备 / 存储）+ 指标卡 + 组成环形图；
  设备页用 `TreeListModel` 展示真实总线层级（`pcib0 → pcib1 → vgapci0/hdac0`），
  PCI/USB 桥默认展开、CPU 16 核聚合可展开；默认隐藏 acpi_perf/hwpstate/无名内部节点，
  开关可显示全量；统一 SVG 线框图标、实时搜索、Grid 详情、右键复制名称/JSON；
  16 核温度叠图 + GPU 独立序列 + 风扇/频率长条；
  NVMe 磨损/温度内联到 ndaX；浅/暗双主题。
- **合规**：不链接任何 GPL 组件（libdevinfo/libgeom/libcam/libusb20/GTK4 均为 BSD/LGPL 允许范围；
  `raw-cpuid`、`libc` 为 MIT/Apache-2.0）；FFI 契约 ABI v1 只尾部追加。

## TUI（默认交互终端）

在终端直接运行 `hwinfo` 会进入全屏 TUI（类似 htop/lazygit）；重定向/管道时自动回退纯文本：

```sh
hwinfo                 # TUI（交互终端）
hwinfo --tui           # 强制 TUI
hwinfo --no-tui        # 强制文本
hwinfo --tui --lang en # 英文 TUI
```

| 按键 | 功能 |
| --- | --- |
| `Tab` / `Shift+Tab` | 概览 / 传感器 / 设备 / 存储 |
| `1`–`4` | 直接切 Tab |
| `↑↓` / `j k` | 选择行 |
| `PgUp/PgDn`, `Home/End` | 快速跳转 |
| `r` | 重新采集设备树 |
| `l` | 中文 / English |
| `?` | 快捷键帮助 |
| `q` / `Esc` | 退出 |

TUI 有固定高度健康摘要卡、实时传感器（1s）、默认过滤内部节点的设备树、存储协议栈/SMART、详情面板与状态栏。
![TUI overview](docs/screenshots/tui-overview.png)

## CLI 文本仪表盘

```sh
hwinfo --no-tui --lang en                     # English text dashboard
hwinfo --no-tui --lang en --no-color          # 管道/日志友好
hwinfo --stats                                # 稳定 key=value
hwinfo --format json                          # 完整 JSON
hwinfo --export report.txt                    # HWiNFO 风格报告
```

展示内容：健康摘要（CPU/GPU/内存/电池/网络）、SMBIOS、CPU/CPUID、AMD/NVIDIA、
设备总线树、传感器、网络接口、存储协议栈与 SMART、USB、PCI/NVMe 深度信息。
`--class` / `--limit` 过滤文本设备树；`HWINFO_LANG=en` 与 `--lang en` 等价。

## 语言 / Language

- CLI：`--lang zh|en`，或环境变量 `HWINFO_LANG=en`
- GUI：启动前 `HWINFO_LANG=en ./hwinfo-gui`；也可在
  `~/.config/hwinfo-freebsd/config.ini` 写 `lang=en`，下次启动生效
- 默认中文；CSV 表头与 JSON 字段保持固定英文，方便脚本消费

## 安装

### 一键安装（预编译 release）

```sh
curl -fsSL https://github.com/Nickhades/hwinfo-freebsd/releases/download/v5.6.0/install.sh -o install.sh
sudo sh install.sh
```

脚本会：

- 检查 FreeBSD amd64 与 base 库（libdevinfo/libgeom/libusb/libcam）
- 缺失时用 `pkg` 安装 `gtk4` / `libdrm`（可加 `--yes` 非交互）
- 优先使用本地 `target/release/`，否则从 GitHub Release 下载并校验 SHA256
- 安装 `hwinfo` / `hwinfo-gui` 到 `/usr/local/bin`，并写 desktop 图标
- `./install.sh --cli-only` 只装 CLI；`./install.sh --check` 只检查；
  `./install.sh --from-source` 从当前源码构建；`./install.sh --uninstall` 卸载

下载脚本也可直接从仓库获取；`HWINFO_VERSION` 可覆盖 release 版本（默认 v5.0.1）。

## 构建

依赖：FreeBSD 15.2、clang、pkgconf、Rust（rustup）、GTK4（GUI），bindgen 需要 libclang。

```sh
# libclang 路径已在 .cargo/config.toml 注入（本机 /usr/local/llvm19/lib）
cargo build --release -p cli -p gui
```

实测产物（LTO + strip，动态链接）：
`target/release/hwinfo` **≈ 846 KB**，`target/release/hwinfo-gui` **≈ 599 KB**。

## 运行

```sh
./target/release/hwinfo --stats               # 分类统计
./target/release/hwinfo --limit 10            # 文本设备树 + 传感器/网络/存储/USB
./target/release/hwinfo --format json         # 完整 JSON（devices/sensors/networks/usb_devices/storage）
sudo ./target/release/hwinfo --format json    # 深度信息（PCI/NVMe/SMBIOS 全表/USB/SMART）
./target/release/hwinfo --export report.txt   # 导出 HWiNFO 风格文本报告
./target/release/hwinfo --export report.json  # 导出完整 JSON（含 CPUID）

./target/release/hwinfo-gui                   # 浅色启动
HWINFO_THEME=dark ./target/release/hwinfo-gui # 暗色启动
sudo ./target/release/hwinfo-gui              # “全量模式”（需 X 权限，建议 XAUTHORITY 加持）
```

GUI 交互：设备页是真实总线树（`TreeListModel`，默认展开根总线与 PCI 桥，如
`pcib0 → pcib1 → vgapci0/hdac0`；子节点带弱竖线、详情顶部显示面包屑路径；
CPU 16 核聚合可展开；刷新/过滤重建后保持“显示内部设备”与展开状态）；设备页下拉
“全部视图 / 仅存储 / 仅网络”，窗口大小、Tab、过滤、刷新率、展开状态保存在
`~/.config/hwinfo-freebsd/config.ini`；顶栏刷新率下拉
500ms/1s/2s/暂停，下载按钮导出 JSON/TXT；点 cpu0 看 CPUID 深度；
传感器页 16 核温度叠图（动态 Y 轴 ±5°C + 渐变 + 圆角）和风扇/频率长条；
存储页自动读取 NVMe SMART 并内联到 ndaX；devd 事件驱动热插拔。

## 打包与 CI

- **贡献指南**：[`CONTRIBUTING.md`](CONTRIBUTING.md)（C/Rust 分工、FFI 安全、降级硬要求、门禁）。
- **FreeBSD Port 骨架**（个人 GitHub 用，不提交官方）：[`packaging/freebsd-port/`](packaging/freebsd-port/)
  （Makefile / pkg-descr / pkg-plist / pkg-message），需在装有 `/usr/ports` 的机器上
  补 `distinfo` + `make cargo-crates` 后提交 Bugzilla。
- **GitHub Actions**：[`.github/workflows/ci.yml`](.github/workflows/ci.yml)
  用 `vmactions/freebsd-vm` 在纯净 FreeBSD 上构建 **CLI**、跑 core crates 的 fmt/clippy、
  可移植测试与 CAM SMART 解析 Mock（GUI 需完整 GTK4 依赖链，本机验证）。
- **路线图**：[`docs/ROADMAP.md`](docs/ROADMAP.md)（devd 热插拔、导出报告、CPUID、真机 SATA SMART）。

## 测试

```sh
cargo test --workspace                        # 非 root 25 项
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings

# root 分支（PCI/NVMe/SMBIOS/USB/m7）
cargo test -p core-rs --test m3_smoke --no-run
sudo $(ls -t target/debug/build/core-rs/*/out/m3_smoke-* | head -1) --nocapture --test-threads=1
```

## 已知限制

- **CAM SMART 未在真实 SATA 硬件跑通**：开发/测试机只有 NVMe（`nda0`），且该环境对 root 也拒绝
  `/dev/pass0`（EPERM）；代码路径（libcam → ATA SMART → SAT 回退）、属性解析、错误降级均已实现，
  非 root/不支持路径有测试覆盖。**欢迎有 SATA 盘的用户补测**（`storage::read_smart("ada0")`）。
- **USB 枚举/SMART/深度信息需要 root**；非 root 时 USB 列表为空、PCI 配置空间等降级为提示。
- USB 与设备树节点的四元匹配是 best-effort（VID/PID + bus/devaddr），匹配不上保留基础属性。
- NVMe SMART 与 SMBIOS 全表需要 root；非 root 仅 kenv 摘要。
- GUI 依赖 GTK4；CLI 不依赖图形库，始终可用。
- GEOM 分区类型展示到 GEOM 类（DISK/PART/LABEL）与 label，不识别文件系统类型。

## 文档与结构

| 文档 | 说明 |
| :--- | :--- |
| [项目清单.txt](项目清单.txt) | **规格书 / 唯一事实来源（SSOT）**：FFI 契约、目录、里程碑 |
| [AGENTS.md](AGENTS.md) | 执行清单 + 本机实测环境事实与坑（含 root/权限/厂商库补丁） |
| [README.en.md](README.en.md) | English README |
| [CONTRIBUTING.md](CONTRIBUTING.md) | 贡献指南：架构约束/门禁/提交流程（中英） |
| [docs/ROADMAP.md](docs/ROADMAP.md) | v1.x 打包 / v2 功能路线图 |
| [docs/screenshots/](docs/screenshots/) | GUI 浅色/暗色截图 |

```text
core-c/   C 核心：devinfo 树、PCI、NVMe、SMBIOS、USB、传感器、网络、存储（CAM/GEOM）
core-sys/ build.rs（cc + bindgen）+ 绑定
core-rs/  安全封装（Device/RAII/Drop）、serde 模型、采集器
cli/      文本/JSON CLI
gui/      GTK4 前端（ColumnView + 按需详情 + 双主题）
```

## 许可证

作者：**Nickhades** — <https://github.com/Nickhades/>

本项目：BSD 2-Clause，见 [LICENSE](LICENSE)。
第三方：`smbios-parser`（Apache-2.0，vendored，含 1 处本地 UB 补丁说明）；其余为 FreeBSD base
`libdevinfo`/`libgeom`/`libcam`/`libusb20` 与 GTK4，许可矩阵见 SSOT §10。**不链接 GPL 组件**。
