/*
 * class_lookup.c — PCI Class Code 查找（core-c/src/pci/class_lookup.c）
 *
 * 两段式：24-bit 精确匹配 → Base Class 回退 → "Unknown PCI device"。
 * 未收录的 SubClass 不会掉队（SSOT §4.2）。
 */
#include <stddef.h>
#include <stdint.h>

#include "hwinfo_pci.h"

static const char *lookup_list(const struct hwinfo_pci_class_entry *table,
                               size_t count, uint32_t code)
{
    size_t i;

    for (i = 0; i < count; i++) {
        if (table[i].code == code) {
            return table[i].name;
        }
    }
    return NULL;
}

const char *hwinfo_pci_class_name(uint32_t class_code)
{
    const char *name;
    uint32_t code = class_code & 0x00ffffffu;

    /* 1) 24-bit 精确匹配（SubClass 名称优先） */
    name = lookup_list(hwinfo_pci_class_table, hwinfo_pci_class_table_count, code);
    if (name != NULL) {
        return name;
    }
    /* 2) Base Class 回退 */
    name = lookup_list(hwinfo_pci_base_class_table,
                       hwinfo_pci_base_class_table_count, code & 0x00ff0000u);
    if (name != NULL) {
        return name;
    }
    return "Unknown PCI device";
}
