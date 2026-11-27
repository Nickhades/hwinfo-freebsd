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

/* ================= 传感器：sysctl 动态枚举（非 root 可用） ================= */

typedef enum {
    HWINFO_SENSOR_OTHER = 0,
    HWINFO_SENSOR_TEMPERATURE,
    HWINFO_SENSOR_FAN,
    HWINFO_SENSOR_VOLTAGE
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

/* ================= 专项采集：NVMe SMART（需 root） ================= */
typedef struct {
    double   temperature_c;      /* 开尔文→摄氏度换算后 */
    uint8_t  percentage_used;
    uint8_t  available_spare;
    uint8_t  critical_warning;
    uint64_t data_units_read;
    uint64_t data_units_written;
} hwinfo_nvme_smart_t;

/*
 * 通过 /dev/nvmeX 的 NVME_PASSTHROUGH_CMD ioctl 读取 SMART/Health（LID=0x02）。
 * 非 root 返回 HWINFO_ERR_PERM；设备不匹配返回 HWINFO_ERR_NOT_FOUND。
 * 本接口的 opaque 辅助函数设计使 Rust 侧无需接触 NVMe 结构体布局。
 */
hwinfo_error_t hwinfo_nvme_read_smart(const hwinfo_device_t *dev,
                                      hwinfo_nvme_smart_t *out,
                                      hwinfo_error_detail_t *err);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_CORE_H */
