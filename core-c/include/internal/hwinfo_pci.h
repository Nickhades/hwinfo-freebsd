/*
 * hwinfo_pci.h — core-c PCI 内部接口
 */
#ifndef HWINFO_PCI_H
#define HWINFO_PCI_H

#include <stddef.h>
#include <stdint.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 设备树节点 → PCI 地址（从 dd_location 的 dbsf=pciD:B:S:F 解析）。 */
typedef struct {
    uint32_t domain;
    uint8_t bus;
    uint8_t slot;
    uint8_t func;
} hwinfo_pci_bdf_t;

/* 打开 /dev/pci（O_RDWR，root）；失败填 err 并返回负 errno 风格错误码。 */
int hwinfo_pci_open(hwinfo_error_detail_t *err);

/* 读配置空间（fd 由 hwinfo_pci_open 得到）；成功返回 0，失败返回 -1 并填 err。 */
int hwinfo_pci_read(int fd, const hwinfo_pci_bdf_t *bdf, uint16_t offset,
                    uint8_t len, uint32_t *out_value,
                    hwinfo_error_detail_t *err);

/* PCI Class Code 名称表（数据表 + 查找算法分离）。 */
struct hwinfo_pci_class_entry {
    uint32_t code;
    const char *name;
};
/* 24-bit 精确表（SubClass 名称） */
extern const struct hwinfo_pci_class_entry hwinfo_pci_class_table[];
extern const size_t hwinfo_pci_class_table_count;
/* Base Class 回退表（code = base << 16） */
extern const struct hwinfo_pci_class_entry hwinfo_pci_base_class_table[];
extern const size_t hwinfo_pci_base_class_table_count;

/* PCI Class Code → 人类可读名称（精确 24-bit → Base Class 回退）。 */
const char *hwinfo_pci_class_name(uint32_t class_code);

/* 把 BAR 原始寄存器解码为结构化描述（64-bit 高位由调用方拼）。 */
void hwinfo_pci_decode_bar(uint32_t raw, hwinfo_pci_bar_t *bar);

/* 从设备 dd_location 解析 BDF。 */
hwinfo_error_t hwinfo_pci_bdf_from_device(const hwinfo_device_t *dev,
                                          hwinfo_pci_bdf_t *out,
                                          hwinfo_error_detail_t *err);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_PCI_H */
