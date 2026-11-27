/*
 * type0_bios.c — Type 0：BIOS 信息（core-c/src/smbios/type0_bios.c）
 */
#include "hwinfo_smbios.h"

static void copy_if_present(char *dst, size_t dst_size, const char *src)
{
    if (src != NULL && src[0] != '\0') {
        hwinfo_smbios_copy_string(dst, dst_size, src);
    }
}

void hwinfo_smbios_fill_bios(hwinfo_smbios_info_t *info,
                             const struct Entry *entry)
{
    const struct BiosInfo *bios = &entry->data.bios_info;

    copy_if_present(info->bios.vendor, sizeof(info->bios.vendor), bios->Vendor);
    copy_if_present(info->bios.version, sizeof(info->bios.version),
                    bios->BIOSVersion);
    copy_if_present(info->bios.date, sizeof(info->bios.date),
                    bios->BIOSReleaseDate);
}
