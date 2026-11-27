/*
 * entry.c — SMBIOS 入口：kenv 摘要 + entry point 定位 + /dev/mem 读表
 * （core-c/src/smbios/entry.c）
 *
 * 双路径（SSOT M5）：
 *   非 root → 只读 kenv 摘要（内核启动时已从 SMBIOS 提取）；
 *   root    → /dev/mem 读 entry point + 全表（含 Type 17 内存条）。
 */
#include <sys/types.h>

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_smbios.h"

#define HWINFO_SMBIOS_HEADER_SIZE 32u
#define HWINFO_SMBIOS_MAX_TABLE (4u * 1024u * 1024u)
#define HWINFO_SMBIOS_LEGACY_START 0xf0000u
#define HWINFO_SMBIOS_LEGACY_LEN 0x10000u

static uint16_t rd16(const uint8_t *p)
{
    return (uint16_t)(p[0] | (p[1] << 8));
}

static uint32_t rd32(const uint8_t *p)
{
    return (uint32_t)p[0] | ((uint32_t)p[1] << 8) | ((uint32_t)p[2] << 16) |
           ((uint32_t)p[3] << 24);
}

static uint64_t rd64(const uint8_t *p)
{
    return (uint64_t)rd32(p) | ((uint64_t)rd32(p + 4) << 32);
}

/* 解析 entry point 结构；成功返回 0。 */
static int parse_entry_point(const uint8_t *entry, uint64_t *table_addr,
                             size_t *table_len, uint8_t *major, uint8_t *minor,
                             uint8_t *entry_type)
{
    if (memcmp(entry, "_SM3_", 5) == 0) {
        size_t entry_size = entry[6];
        unsigned int sum = 0;
        size_t i;
        uint32_t max_size;

        if (entry_size < 24 || entry[10] != 0x01) {
            return -1;
        }
        for (i = 0; i < entry_size; i++) {
            sum += entry[i];
        }
        if ((sum & 0xffu) != 0) {
            return -1;
        }
        max_size = rd32(entry + 0x0c);
        if (max_size == 0 || max_size > HWINFO_SMBIOS_MAX_TABLE) {
            return -1;
        }
        *major = entry[7];
        *minor = entry[8];
        *entry_type = 3;
        *table_len = max_size;
        *table_addr = rd64(entry + 0x10);
        return *table_addr != 0 ? 0 : -1;
    }
    if (memcmp(entry, "_SM_", 4) == 0) {
        unsigned int sum = 0;
        size_t i;
        uint16_t length;
        uint32_t address;

        if (entry[5] != 0x1f || entry[10] != 0x00 ||
            memcmp(entry + 16, "_DMI_", 5) != 0) {
            return -1;
        }
        for (i = 0; i < 0x1fu; i++) {
            sum += entry[i];
        }
        if ((sum & 0xffu) != 0) {
            return -1;
        }
        length = rd16(entry + 0x16);
        address = rd32(entry + 0x18);
        if (length == 0 || address == 0) { /* v2 表长度是 u16，无需再比 4MB */
            return -1;
        }
        *major = entry[6];
        *minor = entry[7];
        *entry_type = 2;
        *table_len = length;
        *table_addr = address;
        return 0;
    }
    return -1;
}

static int read_phys(int fd, uint64_t address, void *buffer, size_t length)
{
    ssize_t rc = pread(fd, buffer, length, (off_t)address);

    return rc == (ssize_t)length ? 0 : -1;
}

/* hint.smbios.0.mem → 物理地址（失败返回 0）。 */
static uint64_t smbios_hint_address(void)
{
    char value[64];
    char *end = NULL;
    unsigned long long address;

    if (hwinfo_smbios_kenv_get("hint.smbios.0.mem", value, sizeof(value)) != 0) {
        return 0;
    }
    errno = 0;
    address = strtoull(value, &end, 0);
    if (errno != 0 || end == value) {
        return 0;
    }
    return (uint64_t)address;
}

/* 传统地址扫描（0xF0000..0xFFFFF），兼容 v2/v3。 */
static int scan_legacy(int fd, uint64_t *table_addr, size_t *table_len,
                       uint8_t *major, uint8_t *minor, uint8_t *entry_type,
                       uint8_t **header_out, size_t *header_len_out)
{
    uint8_t *region = malloc(HWINFO_SMBIOS_LEGACY_LEN);
    size_t offset;
    int found = -1;

    if (region == NULL) {
        return -1;
    }
    if (read_phys(fd, HWINFO_SMBIOS_LEGACY_START, region,
                  HWINFO_SMBIOS_LEGACY_LEN) != 0) {
        free(region);
        return -1;
    }
    for (offset = 0; offset + 32 <= HWINFO_SMBIOS_LEGACY_LEN; offset += 16) {
        uint8_t *entry = region + offset;
        if (memcmp(entry, "_SM_", 4) != 0 && memcmp(entry, "_SM3_", 5) != 0) {
            continue;
        }
        if (parse_entry_point(entry, table_addr, table_len, major, minor,
                              entry_type) != 0) {
            continue;
        }
        *header_len_out = (size_t)entry[6];
        if (*entry_type == 2) {
            *header_len_out = 0x1fu;
        } else if (*header_len_out < 24 || *header_len_out > 32) {
            continue;
        }
        *header_out = malloc(*header_len_out);
        if (*header_out == NULL) {
            break;
        }
        memcpy(*header_out, entry, *header_len_out);
        found = 0;
        break;
    }
    free(region);
    return found;
}

hwinfo_error_t hwinfo_smbios_locate_table(uint8_t **table, size_t *table_len,
                                          uint8_t *major, uint8_t *minor,
                                          uint8_t *entry_point_type,
                                          hwinfo_error_detail_t *err)
{
    uint8_t entry[64];
    uint8_t *header = NULL;
    size_t header_len = 0;
    uint64_t table_addr = 0;
    size_t length = 0;
    uint8_t maj = 0, min = 0, type = 0;
    uint64_t hint;
    int fd;
    int ok = -1;
    int saved;

    hwinfo_err_ok(err);
    if (table == NULL || table_len == NULL || major == NULL || minor == NULL ||
        entry_point_type == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "bad SMBIOS table args");
        return HWINFO_ERR_INVALID_ARG;
    }
    *table = NULL;
    *table_len = 0;
    fd = open("/dev/mem", O_RDONLY);
    if (fd < 0) {
        saved = errno;
        if (saved == EACCES || saved == EPERM) {
            hwinfo_err_set(err, HWINFO_ERR_PERM, saved,
                           "open /dev/mem: root required for SMBIOS table");
        } else if (saved == ENOENT) {
            hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, saved, "/dev/mem missing");
        } else {
            hwinfo_err_set(err, HWINFO_ERR_IOCTL, saved, "open /dev/mem failed");
        }
        return err != NULL ? err->code : HWINFO_ERR_IOCTL;
    }

    hint = smbios_hint_address();
    if (hint != 0 && read_phys(fd, hint, entry, sizeof(entry)) == 0 &&
        parse_entry_point(entry, &table_addr, &length, &maj, &min, &type) == 0) {
        header_len = type == 3 ? (size_t)entry[6] : 0x1fu;
        if (header_len >= 24 && header_len <= 32) {
            header = malloc(header_len);
            if (header != NULL) {
                memcpy(header, entry, header_len);
                ok = 0;
            }
        }
    }
    if (ok != 0) {
        ok = scan_legacy(fd, &table_addr, &length, &maj, &min, &type, &header,
                         &header_len);
    }
    if (ok != 0) {
        close(fd);
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "SMBIOS entry point not found");
        return HWINFO_ERR_NOT_FOUND;
    }

    /* vendor 解析器要求内存布局 = 32 字节头 + 表数据 */
    *table = calloc(1, HWINFO_SMBIOS_HEADER_SIZE + length);
    if (*table == NULL) {
        free(header);
        close(fd);
        hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0, "SMBIOS table allocation failed");
        return HWINFO_ERR_NOMEM;
    }
    memcpy(*table, header, header_len);
    free(header);
    if (read_phys(fd, table_addr, *table + HWINFO_SMBIOS_HEADER_SIZE, length) !=
        0) {
        free(*table);
        *table = NULL;
        close(fd);
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno, "read SMBIOS table failed");
        return HWINFO_ERR_IOCTL;
    }
    close(fd);
    *table_len = HWINFO_SMBIOS_HEADER_SIZE + length;
    *major = maj;
    *minor = min;
    *entry_point_type = type;
    return HWINFO_OK;
}
