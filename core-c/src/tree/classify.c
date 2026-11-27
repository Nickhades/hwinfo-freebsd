/*
 * classify.c — 分类调度（解释层）
 */
#include "hwinfo_tree.h"

void hwinfo_classify(struct hwinfo_device *dev)
{
    if (dev == NULL) {
        return;
    }
    hwinfo_classify_pci(dev);
    if (dev->cls == HWINFO_DEV_UNKNOWN) {
        hwinfo_classify_cpu(dev);
    }
    if (dev->cls == HWINFO_DEV_UNKNOWN) {
        hwinfo_classify_usb(dev);
    }
}
