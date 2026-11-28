/*
 * hwinfo_core.h — FreeBSD 硬件信息采集核心 FFI 契约（ABI v1）
 *
 * 本头文件是 C 核心与 Rust 封装层之间**唯一的信任边界**：
 *   - 所有导出符号使用 hwinfo_ 前缀；
 *   - 设备句柄不透明，C 内部结构变化不影响 ABI；
 *   - 字符串为「借用 + 长度」语义，跨作用域必须显式克隆；
 *   - 错误统一经输出参数 hwinfo_error_detail_t *err 返回，无全局状态。
 *
 * 线程契约：hwinfo_tree_walk() 的回调在**调用线程同步执行**。
 *           libdevinfo 快照不是线程安全的；遍历结束前不得把 dev 指针带到其他线程。
 *
 * ABI 规则：版本号只增不减；结构体/枚举只允许尾部追加，不得重排既有字段。
 */
#ifndef HWINFO_CORE_H
#define HWINFO_CORE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ============================ 版本与 ABI ============================ */
#define HWINFO_CORE_ABI_VERSION 1

/* 返回当前库实现的 ABI 版本。
 * Rust 侧初始化时必须把它与编译期常量 HWINFO_CORE_ABI_VERSION 比对，
 * 不匹配应在封装层直接 panic，不得进入 unsafe。 */
uint32_t hwinfo_core_abi_version(void);

/* ================================ 错误 ============================== */
typedef enum {
    HWINFO_OK = 0,
    HWINFO_ERR_PERM,        /* 权限不足（非 root / EACCES / EPERM） */
    HWINFO_ERR_IOCTL,       /* ioctl 失败，细节见 sys_errno */
    HWINFO_ERR_NOT_FOUND,   /* 设备或属性不存在 */
    HWINFO_ERR_NOMEM,       /* 内存分配失败 */
    HWINFO_ERR_INVALID_ARG, /* 调用方参数非法 */
    HWINFO_ERR_TIMEOUT,     /* 设备无响应 */
    HWINFO_ERR_UNSUPPORTED, /* 硬件/内核版本不支持该能力 */
    HWINFO_ERR_INTERNAL     /* 内部错误（不变量被破坏） */
} hwinfo_error_t;

/*
 * 错误详情。
 * 契约：
 *   - 每个可能失败的函数在入口把 err->code 置为 HWINFO_OK；
 *   - err 允许为 NULL（调用方不关心细节），实现必须判空；
 *   - message 指向静态字符串，调用方不释放；sys_errno 为 0 表示无系统错误。
 */
typedef struct {
    hwinfo_error_t code;
    int            sys_errno;
    const char    *message;
} hwinfo_error_detail_t;

/* ========================= 字符串：借用语义 ========================= */
/*
 * data 不以 NUL 结尾，长度由 len 给出；仅在产生它的作用域内有效：
 *   - 回调内产生 → 本次回调期间有效；
 *   - owned 设备产生 → 直到 hwinfo_device_free 为止。
 *
 * 空串契约：len == 0 时 data 可为 NULL，也可指向空字符串；
 *           调用方必须先判断 len，再解引用 data。
 */
typedef struct {
    const char *data;
    size_t      len;
} hwinfo_str_t;

/* ====================== 设备句柄与分类（不透明） ==================== */
typedef struct hwinfo_device hwinfo_device_t;

typedef enum {
    HWINFO_DEV_UNKNOWN = 0,
    HWINFO_DEV_PCI,
    HWINFO_DEV_USB,
    HWINFO_DEV_CPU,
    HWINFO_DEV_STORAGE
} hwinfo_dev_class_t;

/*
 * 遍历回调，在调用线程同步执行；dev 仅在本次回调期间有效。
 *
 * 返回值语义：
 *   返回 0 继续遍历；
 *   返回非零请求提前停止：
 *     - 若已把 err->code 置为 HWINFO_OK 之外的值，hwinfo_tree_walk 返回该错误码；
 *     - 否则视为**正常提前停止**，hwinfo_tree_walk 返回 HWINFO_OK。
 */
typedef int (*hwinfo_visit_fn)(const hwinfo_device_t *dev,
                               void *userdata,
                               hwinfo_error_detail_t *err);

/*
 * 遍历整棵设备树。
 * 内部流程：devinfo_init() 取快照 → 递归遍历（库只提供直接子节点迭代）
 *          → 逐设备回调 → devinfo_free() 释放快照。
 * 快照在函数返回前释放；回调中拿到的 dev 不得在回调外保留指针。
 */
hwinfo_error_t hwinfo_tree_walk(hwinfo_visit_fn cb,
                                void *userdata,
                                hwinfo_error_detail_t *err);

/* ==================== 设备访问器（dev 有效期内） ==================== */
/* 设备名（struct devinfo_dev.dd_name），可能为空串（未命名设备）。 */
hwinfo_str_t hwinfo_device_name(const hwinfo_device_t *dev);

/* 驱动名（dd_drivername），可能为空串。 */
hwinfo_str_t hwinfo_device_driver(const hwinfo_device_t *dev);

/* 人类可读描述（dd_desc，如 "Host to PCI bridge"），可能为空串；GUI 展示用。 */
hwinfo_str_t hwinfo_device_desc(const hwinfo_device_t *dev);

/* PnP 信息（dd_pnpinfo，含 vendor=/device=/class= 等键值），可能为空串。 */
hwinfo_str_t hwinfo_device_pnpinfo(const hwinfo_device_t *dev);

/* 位置信息（dd_location，含 slot=/function=/dbsf= 等），可能为空串。 */
hwinfo_str_t hwinfo_device_location(const hwinfo_device_t *dev);

/* 本次遍历内的父设备序号；根节点返回 -1（仅遍历回调/owned clone 内有效）。 */
int hwinfo_device_parent_index(const hwinfo_device_t *dev);

/* 设备在遍历树中的深度（根子节点为 0）。 */
int hwinfo_device_depth(const hwinfo_device_t *dev);

/* 设备分类（分类只做解释层，发现层永远是 libdevinfo 原始数据）。 */
hwinfo_dev_class_t hwinfo_device_class(const hwinfo_device_t *dev);

/*
 * 从 dd_pnpinfo 解析 24-bit PCI Class Code（Base/SubClass/ProgIF）。
 * 非 PCI 设备或 pnpinfo 中无 class= 时返回 HWINFO_ERR_NOT_FOUND。
 */
hwinfo_error_t hwinfo_device_pci_class_code(const hwinfo_device_t *dev,
                                            uint32_t *out_cc,
                                            hwinfo_error_detail_t *err);

/* ========================== 所有权转移 ============================ */
/*
 * 深拷贝：返回对象完全独立于 devinfo 快照，可跨回调/线程使用。
 * 契约：
 *   - 必须用 hwinfo_device_free 释放；不得重复释放；不得 free() 裸指针；
 *   - 失败返回 NULL 并填 err（INVALID_ARG / NOMEM）；
 *   - 逐字段 strdup，任一失败时统一走清理路径，不泄漏；
 *   - 各字段可能为空串，clone 时空串也必须正常 strdup。
 */
hwinfo_device_t *hwinfo_device_clone(const hwinfo_device_t *dev,
                                     hwinfo_error_detail_t *err);

void hwinfo_device_free(hwinfo_device_t *dev);

/* ================= CPU 深度：微码 revision（需 root） ================= */

/*
 * 读取当前 CPU 已加载的微码 revision（MSR 0x8B 低 32 位）。
 * 成功返回 HWINFO_OK 并写 *out_revision；非 root 返回 HWINFO_ERR_PERM。
 * 这是 CPUID 之外的补充：部分 AMD 平台 CPUID.01H.EBX 微码字段不可靠。
 */
hwinfo_error_t hwinfo_cpu_microcode(uint32_t *out_revision,
                                    hwinfo_error_detail_t *err);

/* ================= 传感器：sysctl 动态枚举（非 root 可用） ================= */

typedef enum {
    HWINFO_SENSOR_OTHER = 0,
    HWINFO_SENSOR_TEMPERATURE,
    HWINFO_SENSOR_FAN,
    HWINFO_SENSOR_VOLTAGE,
    HWINFO_SENSOR_FREQUENCY
} hwinfo_sensor_kind_t;

/*
 * 一条传感器读数。
 * 所有权：name/label/unit 字符串由传感器列表整体持有，随
 * hwinfo_sensors_free() 一次性释放；在此之前按 hwinfo_str_t 借用语义读取。
 * 不为每种传感器单独建函数：类型由 kind 区分，发现逻辑全部留在 C 侧。
 */
typedef struct {
    hwinfo_str_t         name;  /* sysctl 全名，如 dev.cpu.0.temperature */
    hwinfo_str_t         label; /* sysctl OIDDESCR 描述；为空时回退为 name */
    hwinfo_sensor_kind_t kind;
    double               value;
    hwinfo_str_t         unit;  /* "C" / "RPM" / "V"；未知为空串 */
} hwinfo_sensor_t;

/*
 * 枚举全部可用传感器（C 侧递归扫描 sysctl 树，非 root）。
 * 成功：*out_items 由 C 分配、*out_count 为其长度。
 * 无传感器：*out_items = NULL、*out_count = 0 且返回 HWINFO_OK（不是错误）。
 * 列表必须用 hwinfo_sensors_free() 释放，不得 free() 裸指针。
 */
hwinfo_error_t hwinfo_sensors_enumerate(hwinfo_sensor_t **out_items,
                                        size_t *out_count,
                                        hwinfo_error_detail_t *err);
void hwinfo_sensors_free(hwinfo_sensor_t *items, size_t count);

/* ============= 网络接口：getifaddrs 静态信息 + if_data 统计 ============= */

/* 接口基础信息 + 累计统计（来自 getifaddrs(3) 的 AF_LINK 条目 if_data）。 */
typedef struct {
    hwinfo_str_t name; /* em0 / lo0 / wlan0 */
    hwinfo_str_t mac;  /* "aa:bb:cc:dd:ee:ff"；无 MAC 时 len == 0 */
    uint32_t     mtu;
    uint32_t     flags;   /* IFF_* 原始位 */
    uint8_t      up;      /* IFF_UP */
    uint8_t      running; /* IFF_RUNNING */
    uint8_t      _reserved[2];
    uint64_t     rx_bytes;
    uint64_t     tx_bytes;
    uint64_t     rx_packets;
    uint64_t     tx_packets;
    uint64_t     rx_errors;
    uint64_t     tx_errors;
} hwinfo_net_interface_t;

/* 单条 IP 地址：与接口分表返回，避免在 C 结构里塞二级动态数组。 */
typedef struct {
    hwinfo_str_t ifname;
    hwinfo_str_t address; /* 文本形式，如 192.168.10.52 / fe80::1 */
    uint8_t      family;  /* 4 或 6 */
    uint8_t      prefix_len;
    uint8_t      _reserved[2];
} hwinfo_net_address_t;

hwinfo_error_t hwinfo_net_interfaces_enumerate(
    hwinfo_net_interface_t **out_items, size_t *out_count,
    hwinfo_error_detail_t *err);
void hwinfo_net_interfaces_free(hwinfo_net_interface_t *items, size_t count);

hwinfo_error_t hwinfo_net_addresses_enumerate(hwinfo_net_address_t **out_items,
                                              size_t *out_count,
                                              hwinfo_error_detail_t *err);
void hwinfo_net_addresses_free(hwinfo_net_address_t *items, size_t count);

/* ================= USB：libusb20 枚举（M6，需要 root） ================= */

/* 单个 USB 设备（字符串均为定长数组；无字符串时为空串，Rust 侧兜底 "Unknown USB Device"）。 */
typedef struct {
    uint16_t vendor_id;
    uint16_t product_id;
    uint8_t  bus;
    uint8_t  address;
    uint8_t  class_code;
    uint8_t  subclass;
    uint8_t  protocol;
    uint8_t  speed; /* LIBUSB20_SPEED_* 原始值 */
    uint8_t  _reserved[2];
    char     manufacturer[64];
    char     product[64];
    char     serial[64];
} hwinfo_usb_device_t;

/*
 * 枚举 USB 设备（libusb20，BSD-2-Clause，链接 -lusb）。
 * 非 root 时通常返回空列表且 HWINFO_OK（权限受限设备被内核拒绝）；
 * 成功时 *out_items 由 C 分配，必须用 hwinfo_usb_free() 释放。
 */
hwinfo_error_t hwinfo_usb_enumerate(hwinfo_usb_device_t **out_items,
                                    size_t *out_count,
                                    hwinfo_error_detail_t *err);
void hwinfo_usb_free(hwinfo_usb_device_t *items, size_t count);

/* ================= SMBIOS：kenv 摘要 + /dev/mem 全表（M5） ================= */

/* Linux/Windows 之外，SMBIOS 字符串统一裁剪到定长数组，Rust 无需管理 char* 生命周期。 */
typedef struct {
    char vendor[64];
    char version[64];
    char date[32];
} hwinfo_smbios_bios_t;

typedef struct {
    char manufacturer[64];
    char product[64];
    char serial[64];
} hwinfo_smbios_system_t;

typedef struct {
    char manufacturer[64];
    char product[64];
} hwinfo_smbios_board_t;

/* 单根内存条（Type 17）；未安装的槽位 installed=0 且 size_bytes=0。 */
typedef struct {
    char     locator[32];
    char     manufacturer[64];
    char     serial[32];
    uint64_t size_bytes;
    uint32_t speed_mts;
    uint16_t type;      /* SMBIOS Memory Type 原始值（0x1A=DDR4, 0x22=DDR5 …） */
    uint8_t  installed;
    uint8_t  _reserved[5];
} hwinfo_smbios_memory_t;

typedef struct {
    hwinfo_smbios_bios_t   bios;
    hwinfo_smbios_system_t system;
    hwinfo_smbios_board_t  board;
    uint8_t  table_major;      /* 表版本 major（如 3.4 → 3） */
    uint8_t  table_minor;      /* 表版本 minor */
    uint8_t  entry_point_type; /* 2 或 3；0 表示未定位到 entry */
    uint8_t  full_parsed;      /* 1 = /dev/mem 全表解析成功；0 = 仅 kenv 摘要 */
    uint32_t memory_count;
    uint32_t full_error_code;  /* 全表解析失败时的 HWINFO_ERR_*；0 表示无错误 */
} hwinfo_smbios_info_t;

/*
 * 读取 SMBIOS：
 *   - 永远先读 kenv 摘要（smbios.system.maker 等，**非 root 可用**）；
 *   - 若 /dev/mem 可读（root），再解析 v3/v2 entry point + 全表（含 Type 17 内存条）。
 * 非 root 时返回 HWINFO_OK，full_parsed=0、full_error_code=HWINFO_ERR_PERM、
 * memory 列表为空——调用方据此降级展示，不得视为失败。
 * 成功时 *out_mems 由 C 分配，必须用 hwinfo_smbios_memory_free() 释放（无字符串指针）。
 */
hwinfo_error_t hwinfo_smbios_read(hwinfo_smbios_info_t *out,
                                  hwinfo_smbios_memory_t **out_mems,
                                  size_t *out_count,
                                  hwinfo_error_detail_t *err);
void hwinfo_smbios_memory_free(hwinfo_smbios_memory_t *items, size_t count);

/* ============= PCI 深度：配置空间读取（需要 root，/dev/pci） ============= */

/* 已解码的 BAR 描述。出于安全考虑不做「写全 1 探测大小」，size 由上层按需扩展。 */
typedef struct {
    uint64_t base;        /* 解码后的基地址 */
    uint8_t  is_io;       /* I/O 空间 BAR */
    uint8_t  is_mem64;    /* 64-bit memory BAR */
    uint8_t  prefetchable;
    uint8_t  present;     /* 该 BAR 是否存在 */
} hwinfo_pci_bar_t;

typedef struct {
    uint32_t domain;
    uint8_t  bus;
    uint8_t  slot;
    uint8_t  func;
    uint8_t  revision;
    uint16_t vendor_id;
    uint16_t device_id;
    uint16_t _reserved0;
    uint8_t  has_pcie_link;
    uint8_t  link_speed_code; /* 1=Gen1 … 6=Gen6；0=未知 */
    uint8_t  link_width;      /* xN */
    uint8_t  _reserved1;
    hwinfo_pci_bar_t bars[6];
    /* 追加字段（ABI 尾部追加）：24-bit class code 与人类可读类名 */
    uint32_t class_code;
    char     class_name[64];
} hwinfo_pci_info_t;

/* 原始配置空间读取（1/2/4 字节，offset 支持 0x000..0xFFF 扩展空间）。 */
hwinfo_error_t hwinfo_pci_read_config(uint32_t domain, uint8_t bus, uint8_t slot,
                                      uint8_t func, uint16_t offset, uint8_t len,
                                      uint32_t *out_value,
                                      hwinfo_error_detail_t *err);

/* 读取并解析一个 PCI 设备的 vendor/device、BAR、PCIe Link Status。
 * 非 PCI 设备或 location 无 dbsf= → HWINFO_ERR_NOT_FOUND；
 * 非 root（open /dev/pci O_RDWR 失败）→ HWINFO_ERR_PERM。 */
hwinfo_error_t hwinfo_pci_get_info(const hwinfo_device_t *dev,
                                   hwinfo_pci_info_t *out,
                                   hwinfo_error_detail_t *err);

/* ================= 专项采集：NVMe（需要 root，/dev/nvmeX） ================= */

/* 精简 Controller 信息：C 内部解包 4096 字节 Identify 数据，只回传有效字段。 */
typedef struct {
    char     model[41];   /* NVMe MN，40 字节 + NUL */
    char     serial[21];  /* NVMe SN，20 字节 + NUL */
    char     firmware[9]; /* NVMe FR，8 字节 + NUL */
    uint32_t namespace_count;
    uint32_t namespace_id;
    uint64_t namespace_size; /* 字节数（nsze × sector_size） */
    uint32_t sector_size;
    uint32_t _reserved;
} hwinfo_nvme_controller_info_t;

/*
 * SMART/Health 原始值（C 侧不做任何换算/位解包）：
 *   - temperature_kelvin 由 Rust 侧换算 °C；
 *   - critical_warning 是原始位掩码，由 Rust 侧解包；
 *   - data_units_* 单位由 NVMe 规范定义（1 unit = 512,000 字节）。
 */
typedef struct {
    uint16_t temperature_kelvin;
    uint8_t  available_spare;
    uint8_t  available_spare_threshold;
    uint8_t  percentage_used;
    uint8_t  critical_warning;
    uint8_t  _reserved[2];
    uint64_t data_units_read;
    uint64_t data_units_written;
    uint64_t host_read_commands;
    uint64_t host_write_commands;
    uint64_t power_cycles;
    uint64_t power_on_hours;
    uint64_t unsafe_shutdowns;
    uint64_t media_errors;
    uint32_t warning_temp_time;
    uint32_t error_temp_time;
} hwinfo_nvme_smart_t;

/* 读取 Identify Controller + Identify Namespace（第一命名空间）。 */
hwinfo_error_t hwinfo_nvme_read_info(const hwinfo_device_t *dev,
                                     hwinfo_nvme_controller_info_t *out,
                                     hwinfo_error_detail_t *err);

/* 读取 SMART/Health（Get Log Page LID=0x02）。 */
hwinfo_error_t hwinfo_nvme_read_smart(const hwinfo_device_t *dev,
                                      hwinfo_nvme_smart_t *out,
                                      hwinfo_error_detail_t *err);

/* ================= 存储：ATA/SAT SMART（M7，需要 root） ================= */

/*
 * ATA SMART 属性原始值。未读到的属性保持 0xFFFFFFFF；
 * temperature_celsius 仅在 has_temperature=1 时有效。
 * SMART 读取走 libcam（BSD-2-Clause，链接 -lcam），内部用 CAMGETPASSTHRU
 * 把 /dev/adaX（或 /dev/daX）映射到 pass 设备，不硬编码 pass 编号。
 */
typedef struct {
    uint8_t  supported;            /* 1 = 成功读到 SMART 属性表 */
    uint8_t  enabled;              /* 1 = SMART 已在设备上启用 */
    uint8_t  has_temperature;
    uint8_t  temperature_celsius;
    uint8_t  _reserved[4];
    uint32_t power_on_hours;       /* 属性 9 raw */
    uint32_t reallocated_sectors;  /* 属性 5 raw */
    uint32_t pending_sectors;      /* 属性 197 raw */
    uint32_t uncorrectable_sectors;/* 属性 198 raw */
    uint32_t crc_errors;           /* 属性 199 raw */
    uint32_t wear_leveling;        /* 属性 233/241/177 raw（按顺序取第一个） */
} hwinfo_storage_smart_t;

/* GEOM provider（磁盘/分区/标签；来自 libgeom，非 root 可用）。 */
typedef struct {
    char     name[32];       /* provider 名，如 nda0 / nda0p1 / da0s1 */
    char     parent[32];     /* 父 provider；空串表示无父级 */
    char     class_name[16]; /* GEOM 类：DISK / PART / LABEL … */
    uint64_t size_bytes;
    uint32_t sectorsize;
    uint8_t  is_partition;   /* 1 = 非 DISK 类（分区/标签） */
    uint8_t  _reserved[3];
} hwinfo_storage_provider_t;

/* 枚举 GEOM providers（libgeom geom_gettree；非 root 可用）。 */
hwinfo_error_t hwinfo_storage_enumerate_providers(
    hwinfo_storage_provider_t **out_items, size_t *out_count,
    hwinfo_error_detail_t *err);
void hwinfo_storage_providers_free(hwinfo_storage_provider_t *items,
                                   size_t count);

/* 磁盘列表项（名字来自 kern.disks，动态发现；协议字段 best-effort）。 */
typedef struct {
    char name[32];
    char physical[64];    /* SATA / USB-A / Type-C / PCIe 插槽（M.2/U.2/AIC）… */
    char transport[32];   /* SATA / PCIe / USB / SAS / SD … */
    char protocol[32];    /* AHCI / NVMe / BOT / UASP / SCSI … */
    char protocol_note[128]; /* 降级说明/建议（如 BOT→UASP） */
    char protocol_source[32]; /* name-rule / umass-serial / umass-single … */
} hwinfo_storage_disk_t;

/* 枚举磁盘（sysctl kern.disks；非 root 可用）。C 分配数组 + 配套 free。 */
hwinfo_error_t hwinfo_storage_enumerate(hwinfo_storage_disk_t **out_items,
                                        size_t *out_count,
                                        hwinfo_error_detail_t *err);
void hwinfo_storage_free(hwinfo_storage_disk_t *items, size_t count);

/*
 * 读取指定磁盘（如 "ada0" / "da0"，不含 /dev/ 前缀）的 ATA SMART。
 * 非 root → HWINFO_ERR_PERM；设备不存在 → HWINFO_ERR_NOT_FOUND；
 * ATA 与 SAT 回退都不支持（如 USB 桥接盘）→ HWINFO_ERR_UNSUPPORTED。
 */
hwinfo_error_t hwinfo_storage_read_smart(const char *device_name,
                                         hwinfo_storage_smart_t *out,
                                         hwinfo_error_detail_t *err);

/* 电池信息（ACPI _BIX/_BST；容量统一换算为 mWh）。 */
typedef struct {
    uint8_t  present;
    uint8_t  charging;
    uint8_t  critical;
    uint8_t  has_health;
    uint8_t  health_percent;
    uint8_t  capacity_percent;
    uint8_t  has_cycles;
    uint8_t  _reserved;
    uint32_t design_mwh;
    uint32_t last_full_mwh;
    uint32_t remaining_mwh;
    uint32_t design_voltage_mv;
    uint32_t present_voltage_mv;
    uint32_t cycle_count;
    int32_t  rate_mw;              /* -1 = unknown */
    char     model[32];
    char     serial[32];
    char     note[128];
} hwinfo_battery_info_t;

/* 读取电池 0；无电池/无权限返回错误码，但不崩溃。 */
hwinfo_error_t hwinfo_battery_read(hwinfo_battery_info_t *out,
                                   hwinfo_error_detail_t *err);

/* GPU 实时传感器（AMDGPU；无 libdrm/无权限时 present=0）。 */
typedef struct {
    uint8_t  present;
    uint8_t  vendor;              /* 1 = AMD（当前实现） */
    uint8_t  has_temp;
    uint8_t  has_load;
    uint8_t  has_sclk;
    uint8_t  has_mclk;
    uint8_t  has_vram;
    uint8_t  _reserved;
    int32_t  temp_millicelsius;
    uint32_t load_pct;
    uint32_t sclk_mhz;
    uint32_t mclk_mhz;
    uint64_t vram_total_bytes;
    uint64_t vram_used_bytes;
    char     name[64];
    char     device_name[32];     /* 对应 devinfo 节点，如 vgapci1 */
    char     note[128];
} hwinfo_gpu_info_t;

/* 读取 AMDGPU 传感器；失败只填 note/present=0，不返回半截脏值。 */
hwinfo_error_t hwinfo_gpu_read(hwinfo_gpu_info_t *out,
                               hwinfo_error_detail_t *err);


/* 逐核 CPU 负载（v5.4）：首次调用 -1，之后按 kern.cp_times 差分。 */
#define HWINFO_MAX_CORES 256

typedef struct {
    uint32_t cpu_count;
    float    loads[HWINFO_MAX_CORES]; /* 0.0 ~ 100.0；-1.0 = 本帧无效 */
} hwinfo_cpu_loads_t;

hwinfo_error_t hwinfo_cpu_loads_read(hwinfo_cpu_loads_t *out,
                                     hwinfo_error_detail_t *err);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_CORE_H */
