/*
 * type1_system.c — Type 1：系统信息（core-c/src/smbios/type1_system.c）
 */
#include "hwinfo_smbios.h"

static void copy_if_present(char *dst, size_t dst_size, const char *src)
{
    if (src != NULL && src[0] != '\0') {
        hwinfo_smbios_copy_string(dst, dst_size, src);
    }
}

void hwinfo_smbios_fill_system(hwinfo_smbios_info_t *info,
                               const struct Entry *entry)
{
    const struct SystemInfo *system = &entry->data.system_info;

    copy_if_present(info->system.manufacturer, sizeof(info->system.manufacturer),
                    system->Manufacturer);
    copy_if_present(info->system.product, sizeof(info->system.product),
                    system->ProductName);
    copy_if_present(info->system.serial, sizeof(info->system.serial),
                    system->SerialNumber);
}
