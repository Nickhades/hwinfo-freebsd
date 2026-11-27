/*
 * kenv.c — SMBIOS kenv 摘要路径（core-c/src/smbios/kenv.c）
 *
 * 非 root 快速路径：FreeBSD 内核启动时已把 SMBIOS 关键字段导出到 kenv，
 * 这里只做读取与定长拷贝，不需要 /dev/mem。
 */
#include <errno.h>
#include <kenv.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_smbios.h"

int hwinfo_smbios_kenv_get(const char *name, char *buf, size_t buf_len)
{
    int rc;

    if (buf == NULL || buf_len < 2) {
        return -1;
    }
    memset(buf, 0, buf_len);
    rc = kenv(KENV_GET, name, buf, (int)buf_len);
    if (rc <= 0) {
        buf[0] = '\0';
        return -1;
    }
    buf[buf_len - 1] = '\0';
    return 0;
}

void hwinfo_smbios_copy_string(char *dst, size_t dst_size, const char *src)
{
    size_t i = 0;

    if (dst == NULL || dst_size == 0) {
        return;
    }
    if (src != NULL) {
        while (src[i] != '\0' && i + 1 < dst_size) {
            dst[i] = src[i];
            i++;
        }
    }
    dst[i] = '\0';
}

/* "3.4" → major/minor */
static void parse_version_string(const char *text, uint8_t *major, uint8_t *minor)
{
    unsigned int maj = 0, min = 0;

    if (text == NULL || sscanf(text, "%u.%u", &maj, &min) != 2 || maj > 255u ||
        min > 255u) {
        return;
    }
    *major = (uint8_t)maj;
    *minor = (uint8_t)min;
}

hwinfo_error_t hwinfo_smbios_kenv_summary(hwinfo_smbios_info_t *info,
                                          hwinfo_error_detail_t *err)
{
    char value[256];
    int found = 0;

    hwinfo_err_ok(err);
    if (info == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "info is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    if (hwinfo_smbios_kenv_get("smbios.bios.vendor", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->bios.vendor, sizeof(info->bios.vendor),
                                  value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.bios.version", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->bios.version, sizeof(info->bios.version),
                                  value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.bios.reldate", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->bios.date, sizeof(info->bios.date), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.system.maker", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->system.manufacturer,
                                  sizeof(info->system.manufacturer), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.system.product", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->system.product,
                                  sizeof(info->system.product), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.system.serial", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->system.serial,
                                  sizeof(info->system.serial), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.planar.maker", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->board.manufacturer,
                                  sizeof(info->board.manufacturer), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.planar.product", value, sizeof(value)) == 0) {
        hwinfo_smbios_copy_string(info->board.product,
                                  sizeof(info->board.product), value);
        found++;
    }
    if (hwinfo_smbios_kenv_get("smbios.version", value, sizeof(value)) == 0) {
        parse_version_string(value, &info->table_major, &info->table_minor);
    }
    if (hwinfo_smbios_kenv_get("smbios.entry_point_type", value, sizeof(value)) == 0) {
        if (strstr(value, "v3") != NULL) {
            info->entry_point_type = 3;
        } else if (strstr(value, "v2") != NULL) {
            info->entry_point_type = 2;
        }
    }
    if (found == 0) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0, "no SMBIOS kenv variables");
        return HWINFO_ERR_NOT_FOUND;
    }
    return HWINFO_OK;
}

