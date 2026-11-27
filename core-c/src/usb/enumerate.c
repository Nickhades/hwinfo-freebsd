/*
 * enumerate.c — USB 设备枚举（core-c/src/usb/enumerate.c）
 *
 * libusb20（BSD-2-Clause，链接 -lusb）枚举 → 扁平数组。
 * 非 root 时内核常拒绝访问，list 可能为空但返回 HWINFO_OK（降级，不报错）。
 */
#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_usb.h"

struct usb_list {
    hwinfo_usb_device_t *items;
    size_t count;
    size_t capacity;
};

static int list_push(struct usb_list *list, const hwinfo_usb_device_t *item)
{
    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 8 : list->capacity * 2;
        hwinfo_usb_device_t *items =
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

static int compare_usb(const void *lhs, const void *rhs)
{
    const hwinfo_usb_device_t *a = lhs;
    const hwinfo_usb_device_t *b = rhs;

    if (a->bus != b->bus) {
        return (int)a->bus - (int)b->bus;
    }
    return (int)a->address - (int)b->address;
}

hwinfo_error_t hwinfo_usb_enumerate(hwinfo_usb_device_t **out_items,
                                    size_t *out_count,
                                    hwinfo_error_detail_t *err)
{
    struct usb_list list = {NULL, 0, 0};
    struct libusb20_backend *backend;
    struct libusb20_device *device;

    hwinfo_err_ok(err);
    if (out_items == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "out_items/out_count is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_items = NULL;
    *out_count = 0;

    backend = libusb20_be_alloc_default();
    if (backend == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "libusb20 backend unavailable");
        return HWINFO_ERR_NOT_FOUND;
    }
    for (device = libusb20_be_device_foreach(backend, NULL); device != NULL;
         device = libusb20_be_device_foreach(backend, device)) {
        hwinfo_usb_device_t item;

        hwinfo_usb_fill_device(device, &item);
        if (list_push(&list, &item) != 0) {
            free(list.items);
            libusb20_be_free(backend);
            hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0,
                           "USB device list allocation failed");
            return HWINFO_ERR_NOMEM;
        }
    }
    libusb20_be_free(backend);

    if (list.count > 1) {
        qsort(list.items, list.count, sizeof(*list.items), compare_usb);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_usb_free(hwinfo_usb_device_t *items, size_t count)
{
    (void)count; /* 结构体内是定长字符数组，无内嵌指针 */
    free(items);
}
