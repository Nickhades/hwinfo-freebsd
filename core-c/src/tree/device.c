/*
 * device.c — 设备句柄生命周期与访问器（core-c/src/tree/device.c）
 *
 * 负责：devinfo → 内部视图、clone（深拷贝）、free、以及 FFI 访问器。
 * 唯一释放路径是 hwinfo_device_free；任何字段复制失败都必须走统一清理路径。
 */
#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_tree.h"

static int dup_field(char **dst, const char *src)
{
    *dst = NULL;
    if (src == NULL) {
        return 0; /* 缺失字段保持 NULL，合法 */
    }
    *dst = hwinfo_str_dup(src);
    return *dst != NULL ? 0 : -1;
}

void hwinfo_device_view_from_devinfo(struct hwinfo_device *out,
                                     const struct devinfo_dev *dd)
{
    if (out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (dd == NULL) {
        return;
    }
    /* 借用指针：仅在 devinfo 快照有效期内使用。 */
    out->name = dd->dd_name;
    out->driver = dd->dd_drivername;
    out->desc = dd->dd_desc;
    out->pnpinfo = dd->dd_pnpinfo;
    out->location = dd->dd_location;
    out->parent_index = -1;
    out->depth = 0;
    hwinfo_classify(out);
}

/* ---------------- FFI 访问器 ---------------- */

hwinfo_str_t hwinfo_device_name(const hwinfo_device_t *dev)
{
    return hwinfo_str_from_cstr(dev != NULL ? dev->name : NULL);
}

hwinfo_str_t hwinfo_device_driver(const hwinfo_device_t *dev)
{
    return hwinfo_str_from_cstr(dev != NULL ? dev->driver : NULL);
}

hwinfo_str_t hwinfo_device_desc(const hwinfo_device_t *dev)
{
    return hwinfo_str_from_cstr(dev != NULL ? dev->desc : NULL);
}

hwinfo_str_t hwinfo_device_pnpinfo(const hwinfo_device_t *dev)
{
    return hwinfo_str_from_cstr(dev != NULL ? dev->pnpinfo : NULL);
}

hwinfo_str_t hwinfo_device_location(const hwinfo_device_t *dev)
{
    return hwinfo_str_from_cstr(dev != NULL ? dev->location : NULL);
}

hwinfo_dev_class_t hwinfo_device_class(const hwinfo_device_t *dev)
{
    return dev != NULL ? dev->cls : HWINFO_DEV_UNKNOWN;
}

int hwinfo_device_parent_index(const hwinfo_device_t *dev)
{
    return dev != NULL ? dev->parent_index : -1;
}

int hwinfo_device_depth(const hwinfo_device_t *dev)
{
    return dev != NULL ? dev->depth : 0;
}

hwinfo_error_t hwinfo_device_pci_class_code(const hwinfo_device_t *dev,
                                            uint32_t *out_cc,
                                            hwinfo_error_detail_t *err)
{
    hwinfo_err_ok(err);
    if (dev == NULL || out_cc == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "dev/out_cc is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    if (!dev->has_pci_class) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0,
                       "device has no PCI class code");
        return HWINFO_ERR_NOT_FOUND;
    }
    *out_cc = dev->pci_class_code;
    return HWINFO_OK;
}

/* ---------------- clone / free ---------------- */

hwinfo_device_t *hwinfo_device_clone(const hwinfo_device_t *dev,
                                     hwinfo_error_detail_t *err)
{
    hwinfo_device_t *copy;

    hwinfo_err_ok(err);
    if (dev == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "dev is NULL");
        return NULL;
    }
    copy = calloc(1, sizeof(*copy));
    if (copy == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_NOMEM, errno, "calloc failed");
        return NULL;
    }
    if (dup_field(&copy->name, dev->name) != 0 ||
        dup_field(&copy->driver, dev->driver) != 0 ||
        dup_field(&copy->desc, dev->desc) != 0 ||
        dup_field(&copy->pnpinfo, dev->pnpinfo) != 0 ||
        dup_field(&copy->location, dev->location) != 0) {
        /* 统一清理路径：已复制的字段由 free 释放，不泄漏。 */
        hwinfo_device_free(copy);
        hwinfo_err_set(err, HWINFO_ERR_NOMEM, errno, "string duplication failed");
        return NULL;
    }
    copy->cls = dev->cls;
    copy->pci_class_code = dev->pci_class_code;
    copy->has_pci_class = dev->has_pci_class;
    copy->parent_index = dev->parent_index;
    copy->depth = dev->depth;
    return copy;
}

void hwinfo_device_free(hwinfo_device_t *dev)
{
    if (dev == NULL) {
        return;
    }
    free(dev->name);
    free(dev->driver);
    free(dev->desc);
    free(dev->pnpinfo);
    free(dev->location);
    free(dev);
}
