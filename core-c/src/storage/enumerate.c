/*
 * enumerate.c — 磁盘枚举（core-c/src/storage/enumerate.c）
 *
 * 发现层不硬编码磁盘名：读 sysctl kern.disks（如 "nda0 da0"），
 * 非 root 也可用；SMART 读取再按名字走 cam_smart.c。
 */
#include <sys/types.h>
#include <sys/sysctl.h>

#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_storage.h"

#define DISK_NAME_MAX 32

struct disk_list {
    hwinfo_storage_disk_t *items;
    size_t count;
    size_t capacity;
};

static int list_push(struct disk_list *list, const char *name)
{
    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 8 : list->capacity * 2;
        hwinfo_storage_disk_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    memset(&list->items[list->count], 0, sizeof(list->items[list->count]));
    strncpy(list->items[list->count].name, name,
            sizeof(list->items[list->count].name) - 1);
    list->count++;
    return 0;
}

hwinfo_error_t hwinfo_storage_enumerate(hwinfo_storage_disk_t **out_items,
                                        size_t *out_count,
                                        hwinfo_error_detail_t *err)
{
    char buffer[1024];
    size_t length = sizeof(buffer);
    struct disk_list list = {NULL, 0, 0};
    char *cursor;
    int saved;

    hwinfo_err_ok(err);
    if (out_items == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "out_items/out_count is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_items = NULL;
    *out_count = 0;

    if (sysctlbyname("kern.disks", buffer, &length, NULL, 0) != 0) {
        saved = errno;
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, saved,
                       "sysctl kern.disks failed");
        return HWINFO_ERR_NOT_FOUND;
    }
    buffer[sizeof(buffer) - 1] = '\0';
    cursor = buffer;
    while (*cursor != '\0') {
        char name[DISK_NAME_MAX];
        size_t used = 0;

        while (*cursor == ' ' || *cursor == '\t' || *cursor == '\n') {
            cursor++;
        }
        if (*cursor == '\0') {
            break;
        }
        while (*cursor != '\0' && *cursor != ' ' && *cursor != '\t' &&
               *cursor != '\n' && used + 1 < sizeof(name)) {
            name[used++] = *cursor++;
        }
        name[used] = '\0';
        while (*cursor != '\0' && *cursor != ' ' && *cursor != '\t' &&
               *cursor != '\n') {
            cursor++; /* 超长名字截断丢弃 */
        }
        if (used > 0 && list_push(&list, name) != 0) {
            free(list.items);
            hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0,
                           "disk list allocation failed");
            return HWINFO_ERR_NOMEM;
        }
    }
    for (size_t i = 0; i < list.count; i++) {
        hwinfo_storage_protocol_fill(&list.items[i]);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_storage_free(hwinfo_storage_disk_t *items, size_t count)
{
    (void)count;
    free(items);
}
