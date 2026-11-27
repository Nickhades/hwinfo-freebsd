/*
 * node_match.c — 设备树节点 → NVMe 控制器设备（core-c/src/nvme/node_match.c）
 *
 * 不按总线号硬映射：直接用 devinfo 节点名（nvme0）对应 /dev/nvme0，
 * 且只接受「nvme + 全数字」，排除 nvme0n1 这类命名空间节点。
 */
#include <stdio.h>
#include <string.h>

#include "hwinfo_nvme.h"

static int is_all_digits(const char *text, size_t len)
{
    size_t i;

    if (len == 0) {
        return 0;
    }
    for (i = 0; i < len; i++) {
        if (text[i] < '0' || text[i] > '9') {
            return 0;
        }
    }
    return 1;
}

hwinfo_error_t hwinfo_nvme_devpath(const hwinfo_device_t *dev, char *path,
                                   size_t path_len, hwinfo_error_detail_t *err)
{
    hwinfo_str_t name;
    char controller[32];

    hwinfo_err_ok(err);
    if (dev == NULL || path == NULL || path_len < 8) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "bad device path args");
        return HWINFO_ERR_INVALID_ARG;
    }
    name = hwinfo_device_name(dev);
    if (name.data == NULL || name.len < 5 || name.len >= sizeof(controller) ||
        memcmp(name.data, "nvme", 4) != 0 ||
        !is_all_digits(name.data + 4, name.len - 4)) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "device is not an NVMe controller node");
        return HWINFO_ERR_NOT_FOUND;
    }
    memcpy(controller, name.data, name.len);
    controller[name.len] = '\0';
    if (snprintf(path, path_len, "/dev/%s", controller) >= (int)path_len) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0, "NVMe device path too long");
        return HWINFO_ERR_NOT_FOUND;
    }
    return HWINFO_OK;
}
