/*
 * type2_board.c — Type 2：主板信息（core-c/src/smbios/type2_board.c）
 */
#include "hwinfo_smbios.h"

static void copy_if_present(char *dst, size_t dst_size, const char *src)
{
    if (src != NULL && src[0] != '\0') {
        hwinfo_smbios_copy_string(dst, dst_size, src);
    }
}

void hwinfo_smbios_fill_board(hwinfo_smbios_info_t *info,
                              const struct Entry *entry)
{
    const struct BaseboardInfo *board = &entry->data.baseboard_info;

    copy_if_present(info->board.manufacturer, sizeof(info->board.manufacturer),
                    board->Manufacturer);
    copy_if_present(info->board.product, sizeof(info->board.product),
                    board->Product);
}
