/*
 * dispatch.c — PCI 设备树节点解析与 BAR 解码（core-c/src/pci/dispatch.c）
 *
 * 从 config_space.c 拆出（SSOT 13.1：采集逻辑 .c ≤ 300 行），
 * 负责「设备 → BDF」与「BAR 原始寄存器 → 结构化描述」两件事。
 */
#include <stdio.h>
#include <string.h>

#include "hwinfo_pci.h"

#define HWINFO_PCI_LOCATION_PREFIX "dbsf=pci"

hwinfo_error_t hwinfo_pci_bdf_from_device(const hwinfo_device_t *dev,
                                          hwinfo_pci_bdf_t *out,
                                          hwinfo_error_detail_t *err)
{
    hwinfo_str_t location;
    char text[128];
    const char *cursor;
    unsigned int domain = 0, bus = 0, slot = 0, func = 0;
    size_t copy_len;

    hwinfo_err_ok(err);
    if (dev == NULL || out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "dev/out is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    location = hwinfo_device_location(dev);
    if (location.data == NULL || location.len == 0 ||
        location.len >= sizeof(text)) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "device has no PCI location (dbsf=)");
        return HWINFO_ERR_NOT_FOUND;
    }
    copy_len = location.len < sizeof(text) - 1 ? location.len : sizeof(text) - 1;
    memcpy(text, location.data, copy_len);
    text[copy_len] = '\0';

    cursor = strstr(text, HWINFO_PCI_LOCATION_PREFIX);
    if (cursor == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "device has no PCI location (dbsf=)");
        return HWINFO_ERR_NOT_FOUND;
    }
    cursor += strlen(HWINFO_PCI_LOCATION_PREFIX);
    if (sscanf(cursor, "%u:%u:%u:%u", &domain, &bus, &slot, &func) != 4 ||
        domain > 0xffffu || bus > 0xffu || slot > 0xffu || func > 0xffu) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "cannot parse PCI dbsf= location");
        return HWINFO_ERR_NOT_FOUND;
    }
    out->domain = domain;
    out->bus = (uint8_t)bus;
    out->slot = (uint8_t)slot;
    out->func = (uint8_t)func;
    return HWINFO_OK;
}

/* 解码一个 BAR 寄存器（32-bit 视角；64-bit 由调用方拼高位）。 */
void hwinfo_pci_decode_bar(uint32_t raw, hwinfo_pci_bar_t *bar)
{
    memset(bar, 0, sizeof(*bar));
    if (raw == 0) {
        return;
    }
    bar->present = 1;
    if ((raw & 0x1u) != 0) {
        bar->is_io = 1;
        bar->base = (uint64_t)(raw & 0xfffffffcu);
        return;
    }
    bar->prefetchable = (uint8_t)((raw >> 3) & 0x1u);
    if (((raw >> 1) & 0x3u) == 0x2u) {
        bar->is_mem64 = 1;
    }
    bar->base = (uint64_t)(raw & 0xfffffff0u);
}

