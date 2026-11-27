/*
 * type17_memory.c — Type 17：内存设备/槽位（core-c/src/smbios/type17_memory.c）
 *
 * Size 字段语义（SMBIOS 规范）：
 *   - 0xFFFF → 未知；
 *   - bit15=1 → 单位 KB（低 15 位）；
 *   - 0x7FFF   → 使用 ExtendedSize（MB；bit31=1 时单位 GB）；
 *   - 其余     → 单位 MB。
 * vendor 库已处理字节序，结构体字段是主机序。
 */
#include <string.h>

#include "hwinfo_smbios.h"

static void copy_if_present(char *dst, size_t dst_size, const char *src)
{
    if (src != NULL && src[0] != '\0') {
        hwinfo_smbios_copy_string(dst, dst_size, src);
    }
}

static uint64_t memory_size_bytes(const struct MemoryDevice *device)
{
    uint16_t size = device->Size;
    uint32_t extended = device->ExtendedSize;

    if (size == 0xFFFFu || size == 0) {
        return 0;
    }
    if ((size & 0x8000u) != 0) {
        return (uint64_t)(size & 0x7fffu) * 1024u;
    }
    if (size == 0x7FFFu) {
        if (extended == 0xFFFFFFFFu) {
            return 0;
        }
        if ((extended & 0x80000000u) != 0) {
            return (uint64_t)(extended & 0x7fffffffu) * 1024u * 1024u * 1024u;
        }
        return (uint64_t)extended * 1024u * 1024u;
    }
    return (uint64_t)size * 1024u * 1024u;
}

int hwinfo_smbios_fill_memory(hwinfo_smbios_memory_t *out,
                              const struct Entry *entry)
{
    const struct MemoryDevice *device = &entry->data.memory_device;

    if (out == NULL || entry == NULL) {
        return 0;
    }
    memset(out, 0, sizeof(*out));
    copy_if_present(out->locator, sizeof(out->locator), device->DeviceLocator);
    copy_if_present(out->manufacturer, sizeof(out->manufacturer),
                    device->Manufacturer);
    copy_if_present(out->serial, sizeof(out->serial), device->SerialNumber);

    out->size_bytes = memory_size_bytes(device);
    out->installed = out->size_bytes > 0 ? 1u : 0u;
    out->speed_mts = device->Speed;
    if (out->speed_mts == 0) {
        out->speed_mts = device->ConfiguredClockSpeed;
    }
    out->type = device->MemoryType;
    return 1;
}
