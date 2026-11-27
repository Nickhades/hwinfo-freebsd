/*
 * hwinfo_tree.h — core-c 设备树内部接口
 *
 * 边界规则：只有 tree/ 目录知道 devinfo 结构；其他采集器只接收不透明句柄。
 */
#ifndef HWINFO_TREE_H
#define HWINFO_TREE_H

#include <devinfo.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* FFI 不透明句柄 struct hwinfo_device 的真实定义：仅 core-c 内部可见。
 * 字符串字段均为 owned（strdup 副本，NULL 表示缺失/空）。
 * 空串与 NULL 都合法：空串会正常 strdup，NULL 保持 NULL。 */
struct hwinfo_device {
    char *name;
    char *driver;
    char *desc;
    char *pnpinfo;
    char *location;
    hwinfo_dev_class_t cls;
    uint32_t pci_class_code;
    int has_pci_class;
    /* 在本次 hwinfo_tree_walk 中的序号与父序号（-1=根）。 */
    int parent_index;
    int depth;
};

/* 从 devinfo 节点构造“借用视图”：字符串指向 devinfo 快照内部，不复制。
 * 仅在 devinfo 快照有效期内（即 hwinfo_tree_walk 回调期间）使用；
 * 需要跨作用域保留时，必须走 hwinfo_device_clone()。 */
void hwinfo_device_view_from_devinfo(struct hwinfo_device *out,
                                     const struct devinfo_dev *dd);

/* 分类（解释层）：PCI → CPU → USB 顺序判定；都不匹配保持 HWINFO_DEV_UNKNOWN。
 * 只依赖 devinfo 原始字段，不依赖驱动白名单做“发现”。 */
void hwinfo_classify(struct hwinfo_device *dev);
void hwinfo_classify_pci(struct hwinfo_device *dev);
void hwinfo_classify_cpu(struct hwinfo_device *dev);
void hwinfo_classify_usb(struct hwinfo_device *dev);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_TREE_H */
