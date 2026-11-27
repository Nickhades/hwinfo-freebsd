/*
 * parse.c — 调用 vendor 库解析 SMBIOS 全表并填充扁平结构
 * （core-c/src/smbios/parse.c）
 */
#include <stdlib.h>
#include <string.h>

#include "hwinfo_smbios.h"

struct memory_list {
    hwinfo_smbios_memory_t *items;
    size_t count;
    size_t capacity;
};

static int memory_push(struct memory_list *list,
                       const hwinfo_smbios_memory_t *item)
{
    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 4 : list->capacity * 2;
        hwinfo_smbios_memory_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    list->items[list->count++] = *item;
    return 0;
}

/* vendor 库只认 2.0..2.8 与 3.0；3.x 统一按 3.0 处理。 */
static int parser_version(uint8_t major, uint8_t minor)
{
    if (major >= 3) {
        return SMBIOS_3_0;
    }
    if (major == 2) {
        int version = 0x0200 | minor;

        if (version < SMBIOS_2_0) {
            version = SMBIOS_2_0;
        }
        if (version > SMBIOS_2_8) {
            version = SMBIOS_2_8;
        }
        return version;
    }
    return SMBIOS_3_0;
}

hwinfo_error_t hwinfo_smbios_read(hwinfo_smbios_info_t *out,
                                  hwinfo_smbios_memory_t **out_mems,
                                  size_t *out_count,
                                  hwinfo_error_detail_t *err)
{
    struct memory_list list = {NULL, 0, 0};
    hwinfo_error_detail_t locate_err;
    hwinfo_error_detail_t summary_err;
    hwinfo_error_t locate_rc;
    hwinfo_error_t summary_rc;
    struct ParserContext context;
    uint8_t *table = NULL;
    size_t table_len = 0;
    uint8_t major = 0, minor = 0, entry_type = 0;

    hwinfo_err_ok(err);
    if (out == NULL || out_mems == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "SMBIOS out args are NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(out, 0, sizeof(*out));
    *out_mems = NULL;
    *out_count = 0;

    /* 1) kenv 摘要：非 root 也能拿到主板/BIOS/系统信息 */
    hwinfo_err_ok(&summary_err);
    summary_rc = hwinfo_smbios_kenv_summary(out, &summary_err);

    /* 2) 全表解析：root 才能读 /dev/mem */
    hwinfo_err_ok(&locate_err);
    locate_rc = hwinfo_smbios_locate_table(&table, &table_len, &major, &minor,
                                           &entry_type, &locate_err);
    if (locate_rc != HWINFO_OK) {
        out->full_error_code =
            (uint32_t)(locate_err.code != HWINFO_OK ? locate_err.code : locate_rc);
        if (summary_rc != HWINFO_OK) {
            if (err != NULL) {
                *err = locate_err;
            }
            return locate_rc;
        }
        return HWINFO_OK; /* 降级：只返回 kenv 摘要 */
    }

    out->table_major = major;
    out->table_minor = minor;
    out->entry_point_type = entry_type;
    if (smbios_initialize(&context, table, table_len,
                          parser_version(major, minor)) != SMBERR_OK) {
        out->full_error_code = HWINFO_ERR_INTERNAL;
        free(table);
        return summary_rc == HWINFO_OK ? HWINFO_OK : HWINFO_ERR_INTERNAL;
    }

    for (;;) {
        const struct Entry *entry = NULL;
        int rc = smbios_next(&context, &entry);

        if (rc == SMBERR_END_OF_STREAM) {
            break;
        }
        if (rc != SMBERR_OK) {
            break; /* 表损坏：保留已解析到的部分 */
        }
        switch (entry->type) {
        case TYPE_BIOS_INFO:
            hwinfo_smbios_fill_bios(out, entry);
            break;
        case TYPE_SYSTEM_INFO:
            hwinfo_smbios_fill_system(out, entry);
            break;
        case TYPE_BASEBOARD_INFO:
            hwinfo_smbios_fill_board(out, entry);
            break;
        case TYPE_MEMORY_DEVICE: {
            hwinfo_smbios_memory_t memory;

            if (hwinfo_smbios_fill_memory(&memory, entry) &&
                memory_push(&list, &memory) != 0) {
                free(table);
                free(list.items);
                hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0,
                               "SMBIOS memory list allocation failed");
                return HWINFO_ERR_NOMEM;
            }
            break;
        }
        default:
            break;
        }
    }

    free(table);
    out->full_parsed = 1;
    out->full_error_code = 0;
    out->memory_count = (uint32_t)list.count;
    *out_mems = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_smbios_memory_free(hwinfo_smbios_memory_t *items, size_t count)
{
    (void)count; /* 结构体内是定长字符数组，无内嵌指针 */
    free(items);
}
