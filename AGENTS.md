# AGENTS.md — 执行清单与环境事实（非规格书）

> 规格书（SSOT）= 本目录 `项目清单.txt`（已同步至 ABI v1 定稿与 build.rs 实现）。
> 本文件只做两件事：1) 把 SSOT 不可妥协的规则压缩成执行清单；2) 记录本机实测的环境事实与坑。
> **冲突时以 SSOT 为准。任何偏离 SSOT 的设计，必须先把 SSOT 改掉，再改代码。**

## 0. 项目一句话

FreeBSD 15.2 原生硬件信息采集：C 核心碰硬件 → `hwinfo_core.h` 唯一 FFI 边界 → Rust 安全封装 + serde 建模 → CLI(text/json) + GTK4 GUI（浅/暗双主题）；全流程用 `depth` 表达降级。

## 1. 三条铁律（违反即返工）

1. **可分发下游 / 禁 GPL**：禁 `dmidecode`、`CPU-X`、`pciutils`/`libpci`（GPL-2.0-or-later）、上游 LGPL `libusb-1.0`。FreeBSD base 的 `-lusb`（源码即 libusb20，BSD-2-Clause）可用；PCI 配置空间走 `/dev/pci` ioctl。
2. **不硬编码**：发现层全部动态探测（libdevinfo / sysctl / ioctl）；分类映射表只做解释层。
3. **FFI 是唯一信任边界**：`hwinfo_device_t` 不透明；ABI 只尾部追加；`unsafe` 只在 `core-rs/src/util/str.rs`、`tree/`、`ffi/` 边界；对外只暴露 safe 函数。

**架构定论（M7，不再讨论）**：C 只负责“取数据”（数组/扁平结构跨 FFI），Rust 负责“组装与解释”。
因此 USB 四元匹配（VID/PID + bus/devaddr）**保留在 Rust model 层**，不引入 C 侧 `void *usb_ext`
（避免 clone/free 递归释放与生命周期扩散）。

## 2. 并发顺序（死规则）

```text
主线程：devinfo_init() → 回调内逐设备 hwinfo_device_clone()（逐字段 strdup）
      → devinfo_free()（owned 已脱钩）
工作线程池：只对 owned 设备深度采集（NVMe ioctl / /dev/pci ioctl / libusb / CAM）
      → 合并 HardwareModel → depth 标记
```

**任何工作线程都不得触碰 devinfo 句柄/指针。**

## 3. FFI 契约（以 `core-c/include/hwinfo_core.h` 为准，ABI v1）

- 错误经 `hwinfo_error_detail_t *err` 输出；入口先置 `HWINFO_OK`；err 可为 NULL；message 为静态串。
- `hwinfo_str_t{data,len}` 借用语义、非 NUL 结尾、**空串合法（len==0 时 data 可为 NULL）**；跨作用域必须 clone/`to_owned`。
- 回调同步执行于调用线程；**不加 `Send + 'static`**；结果经 userdata / owned 数据回传。
- 回调提前终止：返回非零且未填 err → 正常提前停止，`hwinfo_tree_walk` 返回 `HWINFO_OK`。
- C 分配必有 free；Rust `Drop` 唯一释放点；clone 逐字段 strdup，任一失败统一清理。
- `hwinfo_core_abi_version()` 与 `HWINFO_CORE_ABI_VERSION` 不匹配 → 封装层 panic。
- ABI v1 现有访问器：name/driver/desc/pnpinfo/location/class + pci_class_code + clone/free + nvme_read_smart；
  传感器/网络用**数组接口**：`hwinfo_sensors_enumerate/free`、`hwinfo_net_{interfaces,addresses}_enumerate/free`
  （C 分配数组 + 配套 free，字符串归数组所有；空列表返回 NULL/0 且 `HWINFO_OK`）。

## 4. 编码规范与文件规模

| 文件类型 | 上限 | 超限拆法 |
| :--- | :--- | :--- |
| 采集逻辑 `.c` | ≤300 行 | 按命令/Type 拆 |
| 数据表 `.c` | 不限 | 表是数据，非复杂度 |
| Rust 模块 `.rs` | ≤250 行 | 按职责拆子模块 |
| 前端控件 `.rs` | ≤200 行 | 一控件一文件 |

- C：公共函数查参填 err；所有分配有释放；禁止在回调保存 dev 指针。
- Rust：safe 函数不收裸指针；`(ptr,len)` 边界同时校验长度与指针；Drop 只调 C 释放函数。
- 提交门禁：`cargo fmt --all --check`、`cargo clippy --all-targets -- -D warnings`、C 侧 ASan/UBSan、非 root 全流程不崩。

## 5. 新增采集器流程（SSOT 13.3）

1. `core-c/src/<domain>/` 分文件 → 2. `include/internal/hwinfo_<domain>.h` → 3. 需暴露才扩 `hwinfo_core.h` → 4. `core-rs/model/<domain>.rs` → 5. `core-rs/collector/<domain>.rs` → 6. C 测试 + Rust `#[cfg(test)]` → 7. build.rs glob 自动纳入（路径基于 `CARGO_MANIFEST_DIR`）。

## 6. 本机环境事实（2026-11-27 实测）

| 项 | 事实 |
| :--- | :--- |
| OS | **FreeBSD 15.2-BETA3** amd64（releng/15.2-n286754），kern.osreldate 1502000 |
| 硬件 | AMD Ryzen 7 7840H（16 CPU）、16 GB、SAMSUNG MZVLB512HBJQ-000L2 NVMe（`nda0`，477G）、Lenovo Legion R7000 APH9；SMBIOS 3.4，entry point **v3 (64-bit)** @ `0x5166f000` |
| 编译器 | `/usr/bin/cc` = clang 21.1.8；base ASan/UBSan runtime 可用 |
| **Rust** | **rustup 用户级已装**：rustc/cargo **1.100.0**（`~/.cargo/bin`，未写入 shell PATH）；rustfmt、clippy 已装 |
| Crate 源 | `index.crates.io` / `static.crates.io` 可达（crates.io API 403 不影响 cargo） |
| libclang | `/usr/local/llvm19/lib/libclang.so`，**必须** `LIBCLANG_PATH`（已在 `.cargo/config.toml` 注入）；PATH 里只有 `llvm-config19` |
| 已装 | gtk4 4.22.5（dev + pkg-config）、pkgconf、cmake、ninja、llvm19、libpciaccess 0.19(MIT)、libpci 3.15.0(**GPL，禁用**)、Xorg（`DISPLAY=:0.0`，GUI 可本机测） |
| root | **已配置免密 sudo**（`/usr/local/etc/sudoers.d/90-zxy-nopasswd`，0440，`sudo -n` 已验证）；`pkg` 被 node_modules 抢占（用 `/usr/sbin/pkg`）；**无 `librt`** |
| 非 root 可用 | devinfo 全树（342 设备）、`sysctl` 全树枚举（`CTL_SYSCTL_NEXT`）、传感器（acpi_thermal/amdtemp/cpu）、`getifaddrs` 接口+统计、`/dev/pci` `PCIOCGETCONF`、`kenv` 28 个 `smbios.*`、geom |
| 非 root 被拒 | `PCIOCREAD`(EPERM)、`/dev/nvme*`(0600 root:wheel)、`/dev/mem`(0640 root:kmem)、`/dev/xpt0`、libusb 枚举、CAM（以上均已经 root 侧验证可读） |
| 链接名实测 | `-ldevinfo`、`-lgeom`、`-lusb` 可用；`-lusb20` **失败**；`-lpci` 不可用且 GPL |

## 7. 当前进度（W1 + M2 + M3 + M5 + M6 + M7 已完成；CAM 真机 SMART 待验证）

```text
Cargo.toml                          # workspace: members = ["core-sys","core-rs","cli","gui"]；default-members 不含 gui
.cargo/config.toml                  # LIBCLANG_PATH=/usr/local/llvm19/lib
.gitignore / LICENSE(BSD-2-Clause) / README.md
core-c/include/hwinfo_core.h        # ABI v1 定稿（设备树 + 传感器/网络数组 API）
core-c/include/internal/{hwinfo_common,hwinfo_tree,hwinfo_sensors,hwinfo_net,hwinfo_pci,hwinfo_nvme,hwinfo_smbios,hwinfo_storage}.h
core-c/src/common/{abi,error,str}.c
core-c/src/tree/{walk,device,classify,classify_pci,classify_cpu,classify_usb}.c
core-c/src/sensors/{scan,temp,fan,volt,describe,cpu_load}.c
core-c/src/net/{ifaddrs,addr,stats}.c
core-c/src/pci/{class_table,class_lookup,config_space,dispatch}.c
core-c/src/nvme/{passthrough,identify_ctrl,identify_ns,smart,node_match}.c
core-c/src/usb/{enumerate,descriptor}.c
core-c/src/smbios/{entry,kenv,parse,type0_bios,type1_system,type2_board,type17_memory}.c
core-c/src/cpu/microcode.c
core-c/src/{battery/battery.c,gpu/amdgpu.c,storage/{enumerate,cam_smart,geom_topology}.c}
core-c/vendor/smbios-parser/                    # Apache-2.0，独立编译不套 -Werror
core-sys/{Cargo.toml,build.rs,src/lib.rs}       # cc + bindgen
core-rs/src/{lib.rs, report.rs, error/*, util/str.rs, ffi/{mod,cpu,sensors,net,pci,nvme,smbios,usb,storage}.rs,
             tree/{mod,device,owned,walk}.rs,
             model/{mod,battery,cpu,cpu_load,depth,device,gpu,sensor,net,pci,nvme,smbios,usb,storage}.rs,
             collector/{mod,battery,cpu,cpu_load,gpu,sensors,net,smbios,usb,storage}.rs}
core-rs/tests/{ffi_smoke,m2_smoke,m3_smoke,m5_smoke,m6_smoke,m7_smoke,m8_smoke}.rs
cli/src/{main.rs, output/{dashboard,devices,tables,storage_sections,smbios,stats,style}.rs,
         tui/{mod,state,ui,ui_detail,ui_overview,ui_panels}.rs}
gui/src/{main,app}.rs,
             report.rs, diagnostic.rs, logger.rs, window/{mod,tabs,cpu_group,detail_panel,device_list,device_rows,
                     row_context,root_hint,focus,devd,wire,status_bar,state,header,timers,load}.rs,
             theme/{mod,light,dark}.rs, icon/mod.rs,
             widgets/{mod,battery_card,battery_trend,gpu_card,smart_bar,sensor_card,multi_chart,
                      sensor_chart,sensor_bars,multi_chart_hover,metric_card,distribution,
                      system_info_card,
                      nvme_health,overview_page,sensor_page,storage_page,storage_protocol,
                      summary_page,summary_cards,summary_inventory,summary_extra,
                      sensor_table,sensor_table_format,sensor_table_group,sensor_group,sensor_group_math,
                      overview_metrics,cpu_load_grid,
                      detail_common,detail_cpu,detail_cpu_group,detail_device,
                      detail_device_deep,detail_overview,detail_usb,detail_storage}.rs}
assets/icon/icon.svg
docs/screenshots/{gui-light,gui-dark,gui-sensors,gui-devices,gui-devices-filter,gui-cpuid,gui-storage,gui-v35-overview,gui-v35-sensors,gui-v35-tree,gui-v35-nvidia,gui-v35-battery-trend,gui-v5-search,gui-v5-chart-hover,gui-v5-pinned,gui-v5-cpu-grid,gui-v5-statusbar,gui-v5-en-overview,gui-v5-en-storage,gui-v5-summary,gui-v5-sensor-table,gui-v5-detail-frame,gui-v5-cpu-load,gui-v5-cpu-chart-agg,gui-v5-sensor-grouped,gui-v5-final-sensors}.png
install.sh                          # FreeBSD 一键安装/依赖检查/下载校验/卸载
docs/ROADMAP.md
README.en.md
.github/workflows/ci.yml
CONTRIBUTING.md
core-c/tests/test_cam_smart_parse.c
packaging/freebsd-port/ (Makefile, pkg-descr, pkg-plist, pkg-message, README.md)
# build.rs 实测 link 行：-l static=hwinfo_core -l devinfo -l geom -l usb
# GUI：cargo build -p gui（gtk4 crate features=["v4_12"]，GTK 4.22 满足）
```

W1 全部落地（C 树层 + Rust 安全封装 + CLI + 冒烟测试）。已验证（本机 FreeBSD 15.2-BETA3，ASan+UBSan 全绿）：
- 递归遍历 **340→342 设备**（342 = 340 + `kldload amdtemp` 新增的 2 个传感器节点；
  设备数随已加载模块变化，测试阈值用 `>=300`）；**PCI=41（与 `pciconf -l` 完全一致）、USB=12、CPU=16、空名设备=111**；
- clone 深拷贝在 `devinfo_free()` 之后字符串仍有效（name/desc 长度和一致，无 UAF）；
- 提前停止（非零 + 未填 err → `HWINFO_OK`）与错误传播（非零 + 填 err → 该错误码）通过；`err=NULL`、非法参数、`clone(NULL)` 均通过；
- 头文件独立 `cc -std=c11 -Wall -Wextra -Werror -pedantic` 编译通过；
- `cargo build -p core-sys`（clang 21 `-Werror` + bindgen 0.73.2/libclang19）、`cargo test` 2/2、fmt/clippy 全绿；
- 已修 bug：`strstr("class=0x")` 曾误匹配 USB 的 `devclass=0x09`（6 台 USB 误判 PCI），改为 token 边界匹配后 PCI=41。

### core-rs / CLI（按用户 5 点设计落实）

- `Device<'a>` 零拷贝借用：访问器返回 `Option<&'a str>`，空串/缺失 → `None`，非法 UTF-8 → `None`，**绝不 panic**；
  跨作用域/跨线程必须 `OwnedDevice::clone_from()`。
- 回调桥：泛型 trampoline + `WalkCtx<F>`（userdata 原样往返），**panic 用 `catch_unwind` 拦截**，
  转为 `Error::VisitorPanicked`，不跨越 FFI 边界；返回 `false` = 正常提前停止（`Ok(())`）。
- `OwnedDevice`: `unsafe impl Send`（完整深拷贝、唯一所有权），**不实现 Sync**；`Device`/`DeviceTree` 均 `!Send + !Sync`。
- `DeviceTree::new()` 先做 ABI 校验（运行期 == 编译期），不匹配返回 `Error::AbiMismatch`。
- **新发现（并发死坑）**：`devinfo_init/free` 是**进程级全局快照**，多线程并发 `walk` 实测 SIGSEGV；
  `core-rs` 已加进程级 `WALK_LOCK` 串行化（并文档禁止在回调里重入 `walk`）。
- CLI：`hwinfo --stats | --class pci|usb|cpu --limit N | --format text|json`；
  实测 `devices=342 pci=41 usb=12 cpu=16`，`ffi_smoke` 6 项 + 单测 3 项 + core-sys 2 项全部通过。

### M2（传感器 + 网络，已完成）

- **传感器**：C 侧用 `CTL_SYSCTL_NEXT` 全树枚举（12.5k 节点 ≈11ms，**不 spawn 子进程**），
  按 `temperature/sensor/fan/volt` 筛候选；温度按 sysctl 格式 `IK`（int Kelvin，10^prec）解码为 °C。
  实测 **18 个**：16×`dev.cpu.N.temperature` + `dev.amdtemp.0.core0.sensor0` + `hw.acpi.thermal.tz0.temperature`
  （AMD 平台同一 die 会重复暴露，属预期；无 `coretemp`/`aibs`，W3 验收按 amdtemp）。
- **网络**：`getifaddrs(3)` 的 AF_LINK 条目直接带 `if_data` 统计（避免按驱动硬编码 `dev.<drv>.0.stats.*`），
  `SIOCGIFMTU` 取 MTU；实测 **4 接口**（lo0/re0/ue0/wlan0）+ **7 地址**（127.0.0.1、::1、ue0 10.83.82.58、wlan0 192.168.10.52 等）。
- **跨语言数组**：C `malloc` 数组 + `hwinfo_*_free`；Rust `ffi/` 模块 RAII（`Drop` 调 C free），
  字段读时立即 copy 成 `String`/数值；空列表返回 `NULL/0` 且 `HWINFO_OK`（不报错）。
- **测试**：`m2_smoke` 3 项（温度合法性、lo0/127.0.0.1/MAC、JSON 三区块）；全仓 **14 项全绿**，fmt/clippy 通过。
- **CLI**：`--stats`、text 三区块（DEVICES/SENSORS/NETWORKS）+ `== DEEP ==`、`--format json` 输出全部字段。


### M3（PCI 配置空间 + NVMe SMART，已完成）

- **PCI**：`ioctl(/dev/pci, PCIOCREAD)`；实测 **fd 必须 O_RDWR**（O_RDONLY 即使 root 也 EPERM），
  非 root 降级。BAR 按 header type 解码（type0=6 个、type1=2 个），不做写探测（避免扰动在线设备）。
  PCIe Link Status 从 capability 链（ID=0x10）读取，带边界 + 回环保护（最多 32 个 cap）。
  实测 vgapci0：`10de:28e0`，BAR0=0x60000000(mem32)、BAR1=0x7a00000000(mem64,pref)、
  BAR2=0x7c00000000(mem64,pref)、BAR3=0x4000(io)，link=Gen1 x8，与 `pciconf -l -b` 一致。
- **NVMe**：唯一出口 `passthrough.c`；4KB 对齐缓冲。**FreeBSD 15.2 前端约定**：
  Identify Controller 用 **cdw10=1**（CNS<<16 被拒）、Get Log Page 用 **nsid=0xFFFFFFFF** 且传 cdw11；
  4096 字节结构不跨 FFI，C 解包为 `hwinfo_nvme_controller_info_t` / 原始 `hwinfo_nvme_smart_t`。
  实测 nvme0（SAMSUNG MZVLB512HBJQ-000L2）：capacity=512110190592B、used=6%、temp=43.85°C、
  spare=100/10、cw=0x00、units_read=293,746,621、hours=16348、media_errors=0 —— 与
  `nvmecontrol identify` / `nvmecontrol logpage -p 2` 完全一致（⚠️ 15.2 的 nvmecontrol **没有 smart 子命令**）。
- **降级**：非 root 时 41 个 PCI 设备全部带 `depth_note=需要 root 权限…`，NVMe 同理；
  depth=full 仅在有深度数据时设置，CLI `== DEEP ==` 区块输出。
- **测试**：`m3_smoke` 3 项：非 root 降级断言；root 下 PCI 与 `pciconf -l -b` 对拍、NVMe 与
  `nvmecontrol logpage -p 2` 对拍（温度允许 ±5°C）。测试二进制需 `sudo` 跑 root 分支：
  `cargo test -p core-rs --test m3_smoke --no-run` 后 `sudo <target>/m3_smoke-*`。
- 全仓测试 **17 项全绿**（非 root），root 侧 m3_smoke 3/3；fmt/clippy 通过。

### M5（SMBIOS，已完成；M4 USB 延后）

- **vendor 隔离**：`smbios-parser`（Apache-2.0）vendored 到 `core-c/vendor/smbios-parser/`，
  只被 `core-c/src/smbios/` 使用；build.rs 的 vendor 块独立编译、**不套 `-Werror`**；
  `hwinfo_core.h` 不出现 vendor 类型。另修了 vendor 的 4 处 `read_uint32/64` 先移位后转类型 UB
  （x86 上 64 位字段会读错），补丁记录在 vendor 的 `README-INTEGRATION.md`。
- **双路径**：非 root 读 kenv 摘要（`smbios.system/bios/planar.*`，实测 8 个字段）；
  root 读 `/dev/mem`：优先 `hint.smbios.0.mem` 指向的 v3 `_SM3_` entry（本机 0x5166f000，
  checksum 校验 → table 0x5166d000 / 2394B），老机器回退 0xF0000–0xFFFFF 扫描 `_SM_`/`_SM3_`。
- **只提取 Type 0/1/2/17**：C 侧解包为定长字符数组扁平结构（Rust 无需管 char* 生命周期）；
  Type 17 处理 Size/ExtendedSize（KB/MB/GB）、Speed、MemoryType、未安装槽位 installed=0。
- **实测**（root）：`table=3.4 entry=v3 slots=2 installed=1 total=17179869184B`；
  已装：`DIMM 0 / Samsung / 16.0 GiB / DDR5 / 5600 MT/s`；空槽位 size=0（本机 DMI 两槽 locator
  都叫 "DIMM 0"，已用独立 Python 结构扫描交叉确认，是固件数据如此，不是解析错误）。
  kenv 与全表在 BIOS vendor/date、系统 manufacturer/product/serial、主板 maker/product 上逐字段一致。
- **降级**：非 root 返回 `HWINFO_OK + full_parsed=0 + full_error_code=PERM`，Rust 侧 `note` 提示
  “SMBIOS 全表解析需要 root”；CLI 把 SMBIOS 面板放在最前（BIOS/SYSTEM/BOARD/TABLE/MEMORY）。
- **测试**：`m5_smoke` 3 项（kenv 逐字段一致；root 下内存条容量/频率 + 总量与 kenv 一致；
  非 root 降级）。全仓 **20 项全绿**（非 root），root 侧 m5_smoke 3/3；fmt/clippy 通过。
- **本机坑**：`/dev/mem` 属 `root:kmem`（0640），非 root 直接 EACCES；v3 entry 地址来自
  `hint.smbios.0.mem`，不要自己猜。

### M6（GUI + PCI 类名 + USB 枚举，已完成；CAM SMART 待）

- **PCI 类名**：`pci/class_table.c`（60+ 条：Base Class 回退表 + 24-bit 精确表）+ `class_lookup.c`
  （精确 → Base 回退）；`hwinfo_pci_info_t` 尾部追加 `class_code`/`class_name[64]`。实测
  `hostb0=Host bridge`、`vgapci0=VGA compatible controller`、`nvme0=NVM Express controller`。
- **USB 枚举**：`usb/{enumerate,descriptor}.c` 走 libusb20（`-lusb`）；`libusb20_be_device_foreach`
  遍历，`libusb20_dev_get_device_desc` 取 VID/PID/class，`libusb20_dev_req_string_simple_sync` 读
  manufacturer/product/serial（需 root 打开设备，失败保持空串）。root 实测 **11 台**（3×XHCI root hub、
  USB2.1/USB3.2 hub、Pixel 6 Pro、Integrated Camera、Bluetooth Radio、USB GAMING MOUSE、ITE、U 盘），
  非 hub 设备 VID/PID 非零；非 root 返回空列表且 `HWINFO_OK`，Rust 侧兜底 “Unknown USB Device”。
- **GTK4 GUI**（`gui/`，零 unsafe）：左侧 `gtk::ColumnView` + `gio::ListStore<BoxedAnyObject>`
  虚拟化渲染 343 设备 + 11 USB；右侧详情按需重建。首屏只跑 `collector::collect_base()`，
  选中 PCI 设备后后台线程 `collect_device_deep(name)`（重新 walk + clone，绝不跨线程持有 devinfo 句柄），
  经 `async-channel` 回主线程更新；`DeviceDeep.note` 显示为黄色降级条。
- **双主题**：`theme/{light,dark}.rs` 输出 `@define-color` 变量 + 公共选择器，`CssProvider` 运行时整体
  替换；`HWINFO_THEME=dark` 可强制暗色启动。**坑**：本机 XSettings 是 Pop-dark，必须同时
  `GtkSettings:gtk-theme-name="Adwaita"` + `gtk-application-prefer-dark-theme`，否则 ColumnView/
  HeaderBar 会混用系统暗色主题（已修并截图验证）。
- **图标/刷新/状态栏**：`assets/icon/icon.svg` 经 `gdk::Texture::from_bytes` 加载（gdk-pixbuf SVG
  loader 可用），失败回退标准图标；刷新按钮后台重采；状态栏显示设备/传感器/网络/USB/SMBIOS/降级状态。
- **坑**：GtkApplication 是 D-Bus 单实例，第二次启动只会激活旧窗口——测试/截图前必须 `pkill hwinfo-gui`。
- 截图：`docs/screenshots/gui-light.png`、`gui-dark.png`（xwd 抓窗口 + Python 转 PNG，含 3 字节
  colormap 偏移/4 字节 stride 处理）。
- **测试**：`m6_smoke` 3 项（PCI 类名、USB root/非 root、懒加载 deep + NotFound）；全仓 **23 项全绿**
  （非 root），root 侧 m6_smoke 3/3；fmt/clippy（含 gui）通过。

### M7（CAM SMART + USB 交叉匹配，已完成；真机 ATA 待验证）

- **磁盘发现**：`storage/enumerate.c` 读 `sysctl kern.disks`（非 root 可用、动态、不硬编码
  `/dev/passX`）；本机首行实测 `nda0`（只有 NVMe，无 SATA）。
- **CAM SMART**：`storage/cam_smart.c` 用 **libcam**（BSD-2-Clause，`-lcam`）：
  `cam_open_device("/dev/adaX|daX", O_RDONLY)` 内部经 CAMGETPASSTHRU 找 pass 设备；
  先 `XPT_ATA_IO` + ATA SMART READ DATA（0xB0/0xD0），失败回退 SAT `ATA PASS-THROUGH(16)`
  （0x85，PIO Data-In）；解析属性 5/9/194/197/198/199/233/241 原始值，未读到的置 `UINT32_MAX`。
- **降级**：非 root → PERM；无 ATA/SAT（NVMe/USB 桥接盘）→ UNSUPPORTED；磁盘不存在 → NOT_FOUND。
  ⚠️ **本机限制**：只有 NVMe（`nda0`），且本会话中 `/dev/pass0` 对 root 也返回 EPERM
  （`dd if=/dev/pass0` 同样 EPERM，疑似环境/Capsicum 限制），因此 **SMART 属性解析未在真机
  ATA 盘上验证**；root 下 `read_smart("nda0")` 返回 UNSUPPORTED/PERM，m7 仅断言“错误码明确 + 不崩溃”。
  Rust 侧 `storage::read_smart(name)` 可单独调用，供有 SATA 盘的环境补测。
- **GEOM 拓扑**：`storage/geom_topology.c` 用 libgeom `geom_gettree()`（BSD-3-Clause）枚举 providers：
  从 `gmesh.lg_class → lg_geom → lg_provider` 取 name/mediasize/sectorsize/GEOM 类，父子关系取
  provider 所属 geom 的 consumer → parent provider。非 root 可读（内核 XML）。
  实测：`nda0` 512110190592B + `nda0p1` 260MiB(label `gpt/efiboot0`)/`nda0p2` 30GiB/`nda0p3` 447GiB；
  `da0` 115.5GiB + `da0s1`/`da0s2`(label `msdosfs/VTOYEFI`)。Rust 侧
  `StorageDevice { size_bytes, partitions: Vec<StoragePartition{parent,class_name,label,…}> }`，
  CLI 树状输出；m7 断言容量、≥3 分区、parent、label。
- **USB 交叉匹配**：没有按建议改 C 侧 `void *usb_ext`，而是在 **model 层**实现
  （`collector/usb.rs::match_to_devices`）：解析 devinfo 的 `pnpinfo` 的
  `vendor=0x… product=0x…` 与 `location` 的 `bus=/devaddr=`，优先四元全匹配，否则 VID/PID 唯一回退；
  匹配结果写进 `DeviceInfo.usb`（可选），无匹配保持 `None`。**架构定论**：C 只取数据、Rust 组装解释；不改 C 侧 `usb_ext`，避免克隆/释放递归与生命周期扩散。
  该决策已固化在 §1，不再讨论迁移。
  实测 root：342 设备中 USB 节点匹配 **6 个**（如 uhub3 ↔ 0bda:5411 USB2.1 Hub，VERIFY pnpinfo
  VID/PID 一致）；非 root 无枚举 → 不匹配。
- **GUI 收尾**：`widgets/sensor_card.rs`（DrawingArea + cairo 半环温度仪表，0°–180°，
  `accent` 主题取色 + <70/70–85/>85 三档、失败 fallback；2s 定时 `collector::sensors::collect()`
  仅更新数值不重采）；状态栏“全量模式/受限模式（缺失 N 项）”+ GestureClick Popover 教 sudo；
  5s `DeviceTree::walk` 计数做热插拔自动刷新。实测：8 核满载 2s 内 46.5→74.0°C 且变橙；
  root 状态栏“全量模式 · 343 设备 · 18 传感器 · 4 网络接口 · 10 USB · LENOVO 83EG”。
  GUI 文件规模已达标：window/ ≤201 行、widgets/ ≤193 行；存储详情含 GEOM 分区/标签列表，
  SMART 缺失时用灰色 `.muted` 文案（不弹错误窗）。
- **测试**：`m7_smoke` 2 项（`kern.disks` + SMART 降级；USB 节点交叉匹配）；root 侧 2/2，
  非 root 全仓 25 项全绿；fmt/clippy（全 workspace 含 gui）通过；C 侧 cam_smart/enumerate 已跑 ASan/UBSan。



### v2.0 GUI 仪表盘（本地已完成；未推送，避免 CI/通知风暴）

- **Tab 架构**：`gtk::Stack` + `StackSwitcher`（概览 / 传感器 / 设备 / 存储）；
  `HWINFO_TAB=overview|sensors|devices|storage` 可直接指定初始页，便于截图/调试。
- **概览页**：6 张大数值卡（CPU 温度/NVMe 寿命/内存/网络/设备/PCI+USB），
  温度与 SMART 按 `<60/60–80/≥80`、`≤5/≤20/>20` 阈值上 `good/warn/bad` 色；
  非 root 内存显示“— 需 root”，不伪造数据。
- **传感器页**：`Sparkline`（DrawingArea+cairo，60 样本环形缓冲，1s 推入）+
  数值按温度阈值着色；1s 轻量 `collector::sensors::collect()`，不重采设备树。
- **存储页**：磁盘卡片（容量/驱动/分区/标签）+ NVMe SMART 进度条（磨损阈值色）；
  ATA SMART 无权限时显示友好灰字（非原始错误码）。
- **设备页**：虚拟化 ColumnView + 分类 emoji 徽标（🧠/🖥/🌐/💾/🔌）；默认隐藏
  `unknown` 内部节点（可开关“显示内部设备”）；行级右键菜单“复制设备名称/复制该设备 JSON”
  （JSON 在 populate 时预计算进 RowData，回调不借模型）；PCIe Link Tooltip 给出代际/
  通道数/理论带宽。
- **概览微调**：指标卡下区改为“左侧 SMBIOS 卡 + 右侧 cairo 环形图（CPU/PCI/USB/网络/传感器占比）”，
  填满右侧留白；`widgets/distribution.rs`、`widgets/system_info_card.rs`。
- **传感器微调**：Sparkline 按当前温度阈值画绿/橙/红曲线，并加同色→透明渐变填充；
  1s 采样；`widgets/sparkline.rs`。
- **设备页微调**：CPU 16 核默认折叠为一个“CPU 核心（16 核）”聚合行，双击行或工具栏
  “CPU 核心”开关展开；聚合行详情 `widgets/detail_cpu_group.rs`；cpuN 右侧详情改为 ACPI，
  去掉重复 ACPI CPU。`window/cpu_group.rs`。
- **存储微调**：`nvme0` 深度数据自动后台补采；`nda0` 卡片内联“已用寿命 6% / 温度 43.9°C /
  备用 100%”，不再提示“去 NVMe 页”；daX 不会误关联 nvmeX。`widgets/nvme_health.rs`。
- **文件拆分**：`window/` 新增 `tabs/device_rows/device_rows/cpu_group/row_context`，
  `widgets/` 新增 `sparkline/metric_card/overview_page/sensor_page/storage_page/distribution/
  system_info_card/nvme_health/detail_cpu_group`；全部 .rs ≤250 行
  （device_rows 236、window/mod 243、overview_page 176、sparkline 173、storage_page 124，
  widgets ≤198）。
- **验证**：`cargo fmt/clippy -D warnings` 全 workspace 通过；25 项非 root 测试全绿；
  截图见 `docs/screenshots/gui-{light,dark,sensors,devices,devices-expanded,storage}.png`。
  未推送 GitHub（避免再次触发 Actions 通知）；用户确认后再 `git push`。
- **崩溃修复（2026-11-28 02:30 SIGBUS）**：root 下 `sudo ./hwinfo-gui` 运行约 2 分钟后
  `SIGBUS`（`/var/log/messages`：pid 17336 hwinfo-gui signal 10）。定位为右键 Popover
  曾以**行控件**为 parent，列表滚动回收行时产生悬垂。已改为 parent 到稳定的
  `ColumnView`，并用 `translate_coordinates` 计算弹窗位置；修复后 root 实例做
  “右键 → 弹窗打开 → 滚动回收行 → 切 Tab” 压力测试存活。改 GUI 代码时注意：
  **不要覆盖正在运行的二进制**（会 SIGBUS/映射失效），构建前先 `pkill hwinfo-gui`。

### v2.1–v2.5 数据深度 / 动态交互（本地完成，未推送）

- **CPU 深度（v2.1）**：`core-rs/collector/cpu.rs` 用 `raw-cpuid`（MIT/Apache-2.0，safe API）
  读 vendor/brand/family/model/stepping/指令集/L1–L3 缓存；**微码 revision 改走 C `cpuctl`
  MSR 0x8B**（`core-c/src/cpu/microcode.c`，root），因为实测 AMD CPUID.01H.EBX 微码字段
  每次调用漂移。新增 `HardwareModel.cpu: Option<CpuInfo>`（serde 可选字段）；GUI 点 cpu0 显示
  CPUID 深度，CPU 聚合行自动使用品牌串。
- **导出报告（v2.2）**：顶栏下载按钮 → GTK `FileDialog` → 完整 JSON 或 HWiNFO 风格 `.txt`；
  `gui/src/report.rs`。
- **devd 热插拔（v2.4）**：`gui/src/window/devd.rs` 用 libc AF_UNIX SOCK_SEQPACKET 连
  `/var/run/devd.seqpacket.pipe`（实测 socket 存在且 world-writable），事件经 async-channel
  回主线程，250ms 防抖后 `load_model()`；socket 失败才回退 15s 轮询。**注意**：这是 GUI 首次
  引入 unsafe（仅 socket open/read/close 三个小函数），其余 GUI 仍零 unsafe。
- **传感器细化（v2.5）**：新增 `SensorKind::Frequency` + C `freq.c`（动态扫 `dev.cpu.N.freq`）；
  `multi_chart.rs` 把 16 个 CPU 核心温度叠成一张 60s 图；`sensor_bars.rs` 风扇/频率长条
  （相对观测峰值，标签绝对值；没有传感器就显示“未检测到”，不伪造）。
- **硬编码边界**：CPU 型号/缓存/指令集全部 CPUID/C MSR；频率来自 sysctl；风扇/频率不存在时
  不显示假数据；devd 路径是 FreeBSD 标准接口，非设备型号硬编码。
- **文件规模**：`window/mod 227`、`device_rows 238`、`sensor_page 162`、`sensor_chart 151`、
  `multi_chart 129`、`report 178`，全部 ≤250。
- **验证**：27 项非 root 测试全绿；fmt/clippy 全 workspace 通过；root 下 CLI 输出
  `microcode=0xa70410a`；GUI 截图 `gui-cpuid.png`、`gui-sensors.png`。
- **未完成/需真机验证**：devd 真实 USB/ACPI 插拔事件未在本会话触发（socket 已连接）；
  导出 FileDialog 的自动化点击被当前 X 叠加窗口阻断，按钮/回调已接线但需人工点一次确认。

### v3.0 导出/动态图表/刷新率（本地完成，未推送）

- **CLI 导出**：报告文本纯函数移到 `core-rs/src/report.rs`，CLI 新增
  `hwinfo --export PATH`（`.json` = 完整模型，`.txt` = HWiNFO 风格）；
  GUI `FileDialog` 只负责选路径 + `fs::write`，不再持有报告生成逻辑。
- **多核图动态缩放**：`multi_chart.rs` 用过去 60s 的 min/max ±5°C padding，
  `LineJoin::Round` + `LineCap::Round`，并给最高温度包络加半透明 LinearGradient 填充；
  纯文本 `report::text` 在 core-rs 单测。
- **刷新率可调**：顶栏 `DropDown`（500ms / 1s / 2s / 暂停）；`timers::restart_sensor_refresh`
  持有/替换 glib SourceId；devd 热插拔路径独立，暂停采样不影响热插拔。
- **验证**：CLI `--export /tmp/report-cli.{txt,json}` 实测写入；JSON 含 CPUID；
  `cargo fmt/clippy` 全 workspace 通过；27 项测试全绿（报告文本测试在 core-rs）。
- **仍未验证**：GUI FileDialog 自动点击受当前 X 叠加窗口影响，需要人工点一次顶栏下载按钮；
  devd 真实插拔事件仍待实机 USB 验证。

### v3.1 总线拓扑树（本地完成，未推送）

- **C 侧 parent**：`tree/walk.c` 递归时给每个节点分配遍历序号，并把
  `parent_index`/`depth` 写进借用视图；`device.c` clone/free 保留；
  `hwinfo_core.h` 尾部追加 `hwinfo_device_parent_index()`/`hwinfo_device_depth()`。
  Rust `DeviceInfo` 新增 `parent: Option<u32>`/`tree_depth: u32`（serde 可选字段）。
- **GUI 真树**：`TreeListModel` + `TreeExpander` + `ColumnView`；
  `device_list.rs` 注册 child ListStore 后才 append 行（否则 create_func 会误判不可展开）；
  根总线与 pcib/xhci 桥默认自动展开，CPU/USB/存储合成组默认折叠。
- **智能过滤**：默认隐藏无名节点、acpi*、acpi_perf/hwpstate、nexus/ram/isab、pci0/pci1
  中间总线、pci_link/atdma/atkbdc/ig4iic 等内部节点；被隐藏节点的可见子设备提升到最近
  可见祖先。勾选“显示内部设备”才显示全量。
- **分类图标**：名称前缀优先于 class：xhci/ehci/uhub→🔌，hostb/pcib→🔗，nvme/nda→💾，
  vga/display→🖥，network→🌐，audio→🔊；避免 unknown 一律灰图标。
- **详情联动**：设备页显示 PCI 类代码、直接子设备/子树设备数；USB devinfo 节点复用
  libusb 描述符（VID/PID、bus/addr、speed、厂商/产品/序列号）；新增 USB/存储合成组详情。
- **视觉/状态**：`.tree-child` 弱 `border-left` 强化层级；详情顶部面包屑只显示默认视图
  可见祖先（如 `pcib0 > pcib1 > vgapci0`）。`RowsView` 用 `expanded: HashSet<tree_id>`
  在刷新/过滤重建后恢复展开；“显示内部设备”开关本身不重建，状态自然保持。跨进程持久化
  未用 `gio::Settings`（需要安装 schema，后续可选）。
- **验证**：root GUI 截图见 `docs/screenshots/gui-devices.png`（pcib0→pcib1→vgapci0/hdac0）；
  `cargo fmt/clippy` 通过；非 root 测试仍全绿（树数据仅追加字段）。

### v3.3 存储协议栈（本地完成，未推送）

- **C 侧**：`hwinfo_storage_disk_t` 尾部追加 `physical/transport/protocol/protocol_note`；
  `storage/protocol.c` 基于 kern.disks 名称（nda/ada/da/mmcsd…）+ `dev.umass.0.%pnpinfo`
  的 `intprotocol=0x50/0x62` 判定 BOT/UASP；不打开 CAM（非 root 可用）。
- **Rust 模型**：新增 `StorageInterface { physical, transport, protocol, note }` 与
  `StorageDevice.interface`；CLI JSON / 文本报告同步输出。
- **GUI 存储页**：每块盘顶部画协议栈
  `物理接口 → 总线通道 → 通信协议 → GEOM 设备`；NVMe 从 nvme0 的 PCIe Link 补真实
  `PCIe Gen3 x4`，BOT 标黄并提示换 UASP 硬盘盒；NVMe x1/Gen1 显示降级警告。
- **实测**：da0 → USB-A/Type-C · USB · BOT（Kingston 描述符 intprotocol=0x50）；
  nda0 → PCIe 插槽（M.2/U.2/AIC）· PCIe Gen3 x4 · NVMe。截图 `gui-storage.png`。
- **限制**：USB 设备到 `daN` 的映射按 umass 描述符 best-effort，多个 USB 盘同时存在时
  可能都标成第一个 umass 的 BOT/UASP；SATA/SAS 无法打开 CAM 时按名称约定推断。27 项测试、
  fmt/clippy 全绿。

### v3.4 USB 精确映射 / 快捷过滤 / 配置持久化（本地完成，未发布）

- **多 umass 精准匹配**：`storage/protocol.c` 用 `/dev/daN` 的 `DIOCGIDENT` 与
  `dev.umass.N.%pnpinfo` 的 `sernum` 匹配；多盘不再都标成第一个 umass。只有在仅一个
  USB 盘且串号不可读时才退化为单盘假设；多盘无法匹配时标 `umass-ambiguous`。
  本机 da0 实测 source=`umass-serial`。
- **协议来源**：`hwinfo_storage_disk_t` 尾部追加 `protocol_source`；UI 显示
  “接口协议栈 · 来源：sysctl 串号匹配 / 盘名推断”，不会把推断冒充 CAM。
- **CAM 限制复查**：`/dev/cam/ctl` 不存在；`/dev/xpt0`、`/dev/pass0` 即使 root 打开也
  EPERM（不是 jail；`cpuctl0` 正常），所以 v3.4 不走 CAM，仍保留未来可选探测设计。
- **快捷过滤**：设备页下拉（全部/仅存储/仅网络）；网络按 PCI base class 0x02 +
  解释层关键字，保留匹配节点的祖先路径；仅存储只显示存储合成根。
- **配置持久化**：`~/.config/hwinfo-freebsd/config.ini`（XDG_CONFIG_HOME 可覆盖）保存
  窗口宽高、最后 Tab、显示内部设备、过滤索引、刷新率索引、展开 tree_id 集合；
  关闭窗口时原子写（`.tmp` → rename）。`window/config.rs` 156 行。
- **验证**：配置恢复到 1080×700、网络过滤、500ms 刷新、展开 `pcib0/pcib2/pcib3`；
  关窗后写回。截图 `gui-devices-filter.png`。fmt/clippy/27 项测试全绿。

### v3.5 电池健康 + GPU 实时传感器（本地完成，未发布）

- **电池**：`core-c/src/battery/battery.c` 打开 `/dev/acpi`，`ACPIIO_BATT_GET_BIX`
  取设计容量/满充容量/循环，`GET_BST` 取剩余/电压/状态；mAh 自动按电压换算 mWh。
  本机实测健康度 **88.9%（53320/60000 mWh）**、286 次循环、电量 99%，概览卡 + 状态栏。
- **GPU**：`core-c/src/gpu/amdgpu.c` 经 `/dev/dri/renderD128` + libdrm_amdgpu 查询
  `AMDGPU_INFO_SENSOR_*`（温度/负载/SCLK/MCLK）与 VRAM heap；本机 iGPU 1002:15bf，
  实测 39–44°C、负载 0–29%、VRAM 约 426MB。概览/传感器页实时卡，树行 `[°C | %]` 徽标。
- **构建降级**：build.rs 用 pkg-config 探测 `libdrm_amdgpu`，有则链接/编译真实查询；
  CI 无库时 C stub 返回 present=0，CLI/GUI 不崩、GPU 卡隐藏。新增 `m8_smoke` 边界测试。
- **NVIDIA**：检测 `/dev/nvidiactl` 是否存在，并以 700ms 严格超时执行
  `nvidia-smi --query-gpu=...`；本机无驱动/无命令，返回 `vendor=NVIDIA` 占位 +
  “传感器不可用”说明，UI 不显示假温度。
- **实时联动**：`RowsView` 维护 `tree_id → (ListStore, position)`；定时器只对 GPU 行做
  `splice` 替换 `RowData`，不重建 TreeListModel；实测展开 `pcib0/pcib5` 持续 8s 未塌陷。
  60s 图把 AMD GPU 温度作为独立紫色序列（缺失不画线、不喂 0），图例固定 GPU 项。
- **电池趋势**：`battery_trend.rs` 保存 300 个 1s 采样（5 分钟电量折线），
  传感器页实时更新；状态显示电量/循环/功耗/充放电。
- **验证**：28 项测试、fmt/clippy 全绿；截图 `gui-v35-overview.png`、`gui-v35-sensors.png`、
  `gui-v35-tree.png`、`gui-v35-nvidia.png`、`gui-v35-battery-trend.png`。

### UI v5 第一批（v3.6 开发中，本地）

- **图标**：`assets/icons/*.svg` 统一线框图标（cpu/bridge/disk/display/network/usb/audio/chip/
  storage/tool），`gui/src/icon/mod.rs` 内嵌 + thread-local texture 缓存；树行改为
  `gtk::Image`，不再用 Emoji。`.tree-child` 改为虚线。
- **搜索**：设备页 `GtkSearchEntry`，按 name/desc/driver/pnpinfo/location 与 USB/磁盘字段
  实时过滤，保留祖先路径并自动展开；清空搜索恢复搜索前展开快照。
- **图表交互**：`multi_chart_hover.rs` 十字准星 + 标准 Tooltip（时间点 + 所有 CPU/AMD GPU 值），
  `multi_chart.rs` 负责准星绘制；Y 轴动态缩放不变。
- 文件：`tree_model 242`、`tree_query 93`、`icon 83`、`multi_chart 191`、`hover 63`。
- **Pin 自定义监控**：`widgets/sensor_pin.rs` 图钉 ToggleButton 写入 AppState 共享
  `Rc<RefCell<HashSet<String>>>`；`widgets/pinned_card.rs` 在概览页按稳定 sysctl key
  渲染，`update_live_sensors` 复用同一 1s 数据流更新，不额外起定时器。
  `config.ini` 增加 `pinned=dev.amdtemp...,...`；实测配置载入后概览显示 `AMD Core0`/
  `ACPI tz0`，关窗写回。
- 文件：`pinned_card 100`、`sensor_pin 33`、`sensor_page 199`、`overview_page 198`。
- 截图：`gui-v5-search.png`、`gui-v5-chart-hover.png`、`gui-v5-pinned.png`。
- **未做**：HeaderBar 菜单、右侧 Grid 化详情、底部全局状态栏。

### UI v5 第二批：Grid 详情 + 全局状态栏（v5.0，本地）

- 详情面板：`detail_common::field_grid/grid_cell` 提供 2–3 列 key/value 网格；
  CPU 厂商/品牌/步进/微码/频率、缓存、指令集改为横向 Grid；
  PCI/NVMe 深层区块拆到 `detail_device_deep.rs` 并用 Grid（BAR 两列、link 并排）。
  `detail_device.rs` 从 220 行降到 91 行，`detail_device_deep 175`，均 ≤200。
- 底部状态栏：`status_bar::StatusBar` 由摘要 + `CPU/GPU/内存/电池/REC` live Label 组成；
  复用 1s `update_live_sensors`，温度超标直接换色；REC 只在录制时显示；
  root 提示 Popover 拆到 `window/root_hint.rs`，status_bar 190 行。
- 截图：`gui-v5-cpu-grid.png`、`gui-v5-statusbar.png`。

### CSV Logging（v3.6，本地）

- `gui/src/logger.rs`：主线程 `std::sync::mpsc::Sender<LogSample>`，独立 writer 线程
  `BufWriter<File>` 拼行 + 每行 flush；写失败经 `async_channel` 回主线程，停止录制并写状态栏。
- 表头固定 7 列：`Timestamp,CPU_Avg_Temp,GPU_Temp,GPU_Load,VRAM_Used,Battery_Pct,Power_Draw`；
  缺失字段留空，保证 Excel 列对齐。
- 采样：复用 `update_live_sensors` 的 1s 数据流，`should_sample` 做 1s 去重
  （500ms 刷新不会重复写、暂停则日志暂停，2s 刷新按 2s 写）。
- UI：HeaderBar 录制 ToggleButton（红点图标）+ `REC HH:MM:SS`；`gtk::FileDialog`
  选路径，默认 `hwinfo_YYYYMMDD_HHMMSS.csv`；关闭窗口自动 stop/join。
- 文件：`logger 213`、`window/mod 236`、`load 40`、`wire 146`、`header 69`。
- 测试：`logger.rs` 单测验证表头与 CSV 行（含空字段对齐）；全仓 **29 项测试**。

### ASan/UBSan 验证（v3.5，2026-11-28）

- `build.rs` 的 sanitizer 是显式开关，避免日常 debug/CI 变慢：
  `HWINFO_SANITIZE=1` + `PROFILE=debug` 时给 C 核心加
  `-fsanitize=address,undefined -fno-omit-frame-pointer -g`。
- 下游最终二进制仍需显式链接参数（build script 的 `rustc-link-arg` 不向
  dependent bin 传播）：
  `HWINFO_SANITIZE=1 cargo rustc -p cli --bin hwinfo -- -C link-arg=-fsanitize=address,undefined`
- **FreeBSD 不支持 ASan `detect_leaks`**，使用
  `ASAN_OPTIONS=detect_leaks=0:halt_on_error=1:abort_on_error=1`
  + `UBSAN_OPTIONS=halt_on_error=1:print_stacktrace=1`。
- 已跑：root `hwinfo --format json` ×20（无错误）、sanitized `m8_smoke`（电池/GPU）、
  GUI 36 次 Tab 切换 + 5 次刷新（无 ASan/UBSan 报告）；普通 `cargo test` 仍 28 项全绿。
- 注意：这不是“无内存泄漏”证明，只是 C 层 ASan/UBSan 边界与非法访问验证；
  LeakSanitizer 在 FreeBSD 当前不可用。

### 诊断 ZIP / 峰值谷值（v5.6.0，本地）

- `diagnostic.rs`：`zip` crate（MIT）生成 `hwinfo_diag_*.zip`：
  `system_summary.txt` / `system_summary_raw.txt`（可选）/ `topology.json` /
  `sensors.csv`（最近 300 个 1s LogSample）/ `config.ini` / `metadata.json`。
- 默认脱敏：SMBIOS 序列号、内存条序列号、USB serial → `***`；MAC 保留 OUI，后 3 字节 xx；
  UI 勾选“包含原始序列号”才写 raw 摘要。导出在线程中执行，结果经 async-channel 回状态栏。
- `AppState.sensor_history` 保存最近 300 个 `LogSample`，不依赖用户是否开启 CSV 录制。
- `multi_chart_hover` 增加近 30s 峰值/谷值；暂停时刷新定时器停止，series 即冻结快照，
  游标只读冻结数据，不查仍在推进的 buffer。
- 新增测试：`peak_valley_in_window` 两项、`diagnostic` 脱敏/ZIP 两项；GUI 共 10 项。
- 文件：`diagnostic 180`、`wire 228`、`multi_chart_hover 117`。

### 离群保护 / 两簇退化（v5.5.1，本地）

- `CORE_UNIFORM_EPS=0.1`；`is_uniform` 用 gap < EPS，不再用 1.0 粗阈值。
- 原始离群核（|temp-avg|>3.0）若超过半数，`outliers` 归空：
  两簇温度（如 8×50°C + 8×42°C）不逐个点名，UI 显示 `平均 46.0°C (区间: 42.0~50.0°C) · 核心间温差较大`。
- 新增单测 `two_clusters_do_not_name_more_than_half`：
  `is_uniform=false`、`outliers.is_empty()`、avg/max/min 正确。
- 首帧无温度数据时 Expander 显示 `CPU 核心组 (16) · --°C`，不显示伪造的 0.0°C。
- 全仓 **39 项测试**、fmt/clippy 全绿。

### 聚合 / Expander 持久化（v5.5.0，本地）

- 纯函数 `sensor_group_math::aggregate_core_temps`：空数组、全同值、离群三种单测；
  `CORE_OUTLIER_DELTA=3.0`，输出 avg/min/max/outliers/is_uniform。
- `sensor_group::CpuGroup`：`gtk::Expander` 默认折叠；折叠标签显示
  `CPU 核心组 (16) · avg°C`，展开只显示 summary 与离群核（最多 4 条），不生成 16 行。
- `sensor_page` 的逐核负载也放进 Expander；两个展开状态写入
  `config.ini` 的 `core_group_expanded` / `load_group_expanded`，关闭窗口原子保存。
- `sensor_table` 不再重复 CPU 核心组行（由 Expander 承担），频率行继续剔除。
- 新增 4 个 GUI 单测（3 聚合 + 既有 logger）；全仓 **38 项测试**。
- 截图：`gui-v5-final-sensors.png`。

### 逐核负载聚合 / 去噪（v5.4.1，本地）

- `sensor_chart` 不再画 16 条线：CPU 均温 + CPU 最高 + GPU 三序列，
  min/max 用 `multi_chart` 的半透明背景带；图例只保留三项。
- `sensor_table` 将 `dev.cpu.*.temperature` 聚合成 `CPU 核心组 (16)` 一行
  （当前/最小/最大/平均 + 进度条），移除表内重复的 `Current CPU frequency`。
- 逐核 CPU 负载默认收进 `gtk::Expander`（默认折叠），打开才显示 16 行。
- `sensor_table_group` 负责分组、名字与聚合；`sensor_table_format` 负责值/状态色。
- 文件：`sensor_chart 170`、`sensor_table 181`、`sensor_table_group 98`、
  `multi_chart 247`；全仓 35 项测试、fmt/clippy 全绿。
- 截图：`gui-v5-cpu-chart-agg.png`、`gui-v5-sensor-grouped.png`。

### 逐核 CPU 负载（v5.4.0，本地）

- C：`sensors/cpu_load.c` 读 `kern.cp_times`，静态 prev tick + pthread mutex；
  首帧全部 `-1`，tick 回绕单核跳过，返回 `hwinfo_cpu_loads_t{cpu_count, loads[256]}`。
- ABI：`hwinfo_core.h` 尾部追加 `hwinfo_cpu_loads_read`；ABI v1 尾部追加，不破坏旧调用。
- Rust：`ffi/cpu_load.rs` → `CpuLoad{cores: CoreLoad{load_percent: Option<f32>}}`，
  `collector/cpu_load.rs` 1s 采样；`HardwareModel.cpu_loads` 可选 JSON 字段；
  `m9_cpu_load` 测试首次 None、1.1s 后有效且 0–100。
- GUI：`cpu_load_grid` 固定 16 行，`ProgressBar` 5px（low/mid/high CSS），
  当前/最小/最大/平均；在 sensor timer 内更新，绝不重建 Grid。
- 文件：C 87、model 17、ffi 34、collector 8、grid 185；全仓 35 项测试。
- 截图：`gui-v5-cpu-load.png`。

### HWiNFO 风格 UI（v5.3.0，本地）

- 默认“摘要”Tab：`summary_page` + `summary_cards/inventory/extra`，Frame+Grid 卡片矩阵
  （CPU / 平台 / GPU / 内存 / 存储 / 网络 / USB / 传感器 / 健康），默认页改为 summary。
- 传感器页：`sensor_table` 表头 `名称|当前|最小|最大|平均|进度条|Pin`，1s 采样累计 min/max/avg；
  `sensor_table_format` 负责值格式/状态色/归一化；CSS 4px 极细 progressbar。
- 详情：`detail_common::frame` 把基本信息/CPUID/缓存/PCI 配置空间/NVMe SMART 包成
  Frame 分组，替换裸 section+Grid；`section`/`line`/`muted` 统一走 i18n。
- 图表：`multi_chart` 背景改 4 条水平网格线；已有包络面积填充保留。
- 文件：`summary_page 42`、`summary_cards 200`、`summary_inventory 112`、`summary_extra 133`、
  `sensor_table 163`、`sensor_table_format 81`、`overview_metrics 45`、`overview_page 169`、
  `window/build 199`、`window/mod 85`，均达标。
- 截图：`gui-v5-summary.png`、`gui-v5-sensor-table.png`、`gui-v5-detail-frame.png`。

### GUI SIGBUS 崩溃修复（v5.2.2）

- 用户 core：signal 10 SIGBUS，主线程 RIP=`gtk_widget_is_ancestor+41`，
  `rdi/r14` 指向 `0xaaaaaaaa...` 毒化内存 → GTK 控件已销毁但焦点/tooltip 仍持有指针。
- 修复：
  - `window/focus.rs`：销毁/重建 `detail/overview/sensors/storage` 前，若焦点在子树内，
    先 `GtkWindow::set_focus(None)`；`RowsView::populate` 重建树前同样处理。
  - `RowsView::update_gpu_badge`：焦点在设备列表内时跳过 1s splice，避免替换行时焦点悬垂。
  - 窗口关闭：`closed` 标志 + 移除 sensor timer；sensor/fallback/deep drain 回调全部提前退出。
  - 移除可回收行 label 的 tooltip（GPU 徽标每秒 splice 时 tooltip 可能持有旧 label）；
    设备详情面板仍展示副标题。
- 全仓 34 项测试/fmt/clippy 通过；待用户真实使用复验。

### TUI 交互终端（v5.2.0，本地）

- CLI 交互终端自动进入 ratatui/crossterm 全屏 TUI；管道/重定向自动回退文本，
  `--tui` / `--no-tui` 可强制。备用屏幕 + raw mode，Drop guard 保证退出恢复。
- Tab 概览/传感器/设备/存储；设备树按真实父子缩进；传感器 1s 刷新；
  详情面板含 PCI/NVMe/SMART/协议栈；`l` 中英切换、`r` 重采、`?` 帮助、`q` 退出。
- 依赖 `ratatui 0.29` + `crossterm 0.28`（均 MIT/Apache 兼容，不引入 GPL）。
- 文件：`tui/mod 112`、`state 217`、`devices 82`、`ui 199`、`ui_detail 215`、
  `ui_overview 237`、`ui_system 83`、`ui_panels 118`，全部 ≤250。
- 实测 pty 启动/Tab/帮助/q 退出无 panic；`--no-tui` 文本路径继续由 34 项测试覆盖。
- v5.2.1 调优：概览卡固定 6 行、设备树默认过滤内部节点（`a` 展开）、传感器按类型排序、
  容量一位小数；截图 `tui-overview.png`。

### CLI 富仪表盘 + 双语（v5.1.0，本地）

- `core-rs/src/i18n.rs`：进程级 `Lang::{Zh,En}` + `tr(zh,en)`；`HWINFO_LANG` / CLI
  `--lang` / GUI config `lang=` 三处入口。核心降级文案（storage/gpu/depth）也按语言生成。
- CLI 拆为 `output/{dashboard,devices,tables,storage_sections,smbios,stats,style}.rs`：
  健康摘要、SMBIOS、CPU/CPUID、GPU/电池、总线树、传感器、网络、存储协议栈、USB、
  PCI/NVMe 深度；ANSI 颜色尊重 TTY/`NO_COLOR`/`--no-color`。
- GUI：概览/传感器/存储/状态栏/协议栈/部分详情标签双语；`HWINFO_LANG=en` 或
  `config.ini lang=en` 启动英文；详情通用 helper 经 `i18n::text` 精确翻译。
- 测试：CLI 3 项双语/统计测试 + i18n 单测；全仓 **34 项**；fmt/clippy 全绿。
- 截图：`gui-v5-en-overview.png`、`gui-v5-en-storage.png`。

### 存储 SMART 文案修复（v5.0.1 开发中）

- 旧 fallback 把任何 `da*` 的 ATA/SAT SMART 失败统一写成
  “NVMe/控制器未启用或需 SAT 桥接”，对 USB BOT 盘是错误解释。
- 现在按 `StorageInterface.protocol/transport` 分型：
  BOT → 明确“USB BOT 桥接通常不透传 ATA SMART”；
  UASP → “UASP 桥接未透传 ATA SMART”；
  USB Mass Storage / 其它 USB → 通用桥接说明；
  `da` 非 USB → SAS/SCSI 日志页说明；`ada` → ATA 控制器/固件未报告。
- 实测 root：`da1` 得到 BOT 桥接说明；`nda0` 保持“SMART 见 NVMe 页”。
  新增 1 项协议分型测试，全仓 30 项测试。

### install.sh（v5.0.0，本机验证）

- 检查 FreeBSD/base 库；缺失包用 `/usr/sbin/pkg install -y gtk4 libdrm`（可 `--yes`）。
- 优先本地 `target/release/`；否则从 `HWINFO_BASE_URL`/GitHub Release 下载
  `hwinfo`/`hwinfo-gui`/`SHA256SUMS`，校验后 `chmod 0755`。
- 安装 CLI/GUI + desktop/icon；支持 `--cli-only`、`--check`、`--from-source`、`--uninstall`。
- 实测：本地安装到 `/tmp`、本地 HTTP 模拟下载+校验安装、卸载；`sh -n` 通过。
  网络直连 GitHub 下载受当前环境连接波动影响，脚本已优先 curl 并回退 fetch。

### root 验收实测（2026-11-27，`sudo -n`）

- **NVMe**：`nvmecontrol identify nvme0` OK（SAMSUNG MZVLB512HBJQ-000L2 / FW 3L1QEXF7 / NVMe 1.3.0）；
  健康页 `nvmecontrol logpage -p 2 nvme0` → 温度 317K/43.85°C、`percentage_used=6`、`available_spare=100`、
  `critical_warning=0x00`、`data_units_read=293746499`、`data_units_written=95924824`。
  ⚠️ **FreeBSD 15.2 的 nvmecontrol 没有 `smart` 子命令**，对比测试要用 `logpage -p 2`。
- **PCI**：`pciconf -r` 配置空间可读；扩展配置空间 offset 0x100 也可读（BAR / PCIe Link Status 的 M3 前提成立）。
- **USB**：`usbconfig list` 枚举到 10 个 ugen（相机/蓝牙/手机/hub），`dump_device_desc` 可读（libusb 层 M4 前提成立）。
- **CAM**：`camcontrol devlist` 可用（SAMSUNG … at scbus0 pass0,nda0）。
- **SMBIOS**：`/dev/mem` @ `0x5166f000` 读到 v3 entry：anchor `_SM3_`、**checksum 校验通过**、
  table address `0x5166d000`、max size 2394；表首 Type 0（len 26）→ M5 的 v3 路径已可实测。
- **传感器**：`kldload amdtemp` 成功 → `dev.cpu.N.temperature` / `dev.amdtemp.N.core0.sensor0` 可用（AMD 平台无 coretemp/aibs，W3 验收按 amdtemp 调整）。

## 8. 已解决的 SSOT 偏差（已在 项目清单.txt 修正）

C1 `-lusb20`→`-lusb`；C2 删 libpci 改 `/dev/pci` ioctl；C3 GTK4 LGPL-2.1+ 入矩阵；C5 build.rs 用 `CARGO_MANIFEST_DIR`（并删 `-lrt`）；C6 devinfo 递归/空名/desc；C7 补 net 模块（getifaddrs）；C8 根 tests 拆到 cli/tests + core-rs/tests；C9 工具链已装。

## 9. 待办 / 待决策

1. **C4**：vendored `smbios-parser`（brunexgeek/smbios-parser，Apache-2.0）需验证支持 **SMBIOS 3.x 64-bit entry point**；非 root 走 kenv 摘要、全表走 `/dev/mem`(root)。
2. ~~C10 root 验收~~ **已解除**（免密 sudo），验收数据见 §7；M3+ 可直接用 `sudo -n` 跑。
3. ~~git init + LICENSE~~ **已完成**：main 分支首个提交；LICENSE = BSD-2-Clause；workspace 根沿用当前目录（SSOT 的 `hwinfo-freebsd/` 视为图示名）。
4. **M7 已完成**（CAM SMART + USB 交叉匹配，见 §7）。剩余待补：
   - **真机 ATA SMART 验证**（需 SATA/SAS 盘；本机只有 NVMe）。root 下 `/dev/pass0` 本会话 EPERM，
     也需在正常环境复查。
   - ~~USB 匹配迁 C 侧~~ **架构定论：不迁**（见 §1：C 取数据，Rust 组装解释）。
   - ~~GUI 大文件拆分 / GEOM 分区展示 / `geom_topology.c`~~ **已完成**（见 §7：window/ 拆为
     device_list/status_bar/state/header/timers；widgets/ 拆为 detail_*；GEOM provider 拓扑 + 分区入 GUI）。
5. **分发/社区化（v1.x，骨架就绪；仅发个人 GitHub，不提交官方）**：
   - `packaging/freebsd-port/`：Makefile（USES=cargo + gtk40 + BSD2/APACHE20 双许可）、
     pkg-descr/plist/message、README；**不提交 FreeBSD Bugzilla**，作为个人 GitHub
     overlay/本地打包参考。C 侧 vendor 是源码不是 Cargo vendor，无需 CARGO_USE_CARGO_VENDOR
     或 files/patch；MAINTAINER 目前用 GitHub noreply 占位。
   - `.github/workflows/ci.yml`：vmactions/freebsd-vm + rustup（rustfmt/clippy 硬门禁）
     构建 **CLI**、跑可移植测试与 CAM SMART 解析 Mock；GUI 依赖完整 GTK4 链，本机验证；
     硬件 smoke 留真机。
   - `README.en.md` 双语入口、`CONTRIBUTING.md`（中英贡献指南）、`docs/ROADMAP.md`
     （devd 热插拔/导出报告/CPUID/真机 SATA）。
   - **CAM SMART 解析 Mock**：`core-c/tests/test_cam_smart_parse.c` 用硬编码 512B
     ATA SMART 数据断言温度/通电小时/重映射/CRC/磨损/哨兵，已 ASan/UBSan 通过。
