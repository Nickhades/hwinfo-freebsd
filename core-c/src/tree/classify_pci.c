/*
 * classify_pci.c — PCI 识别
 *
 * 来源：dd_pnpinfo 形如
 *   vendor=0x1022 device=0x14e8 subvendor=0x17aa subdevice=0x3813 class=0x060000
 * 取 class=0x 后 24-bit（Base<<16 | SubClass<<8 | ProgIF）。
 * 分类是解释层：即使 class 未收录也不丢弃设备（UNKNOWN 保持原样）。
 */
#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_tree.h"

#define HWINFO_PCI_CLASS_PREFIX "class=0x"
#define HWINFO_PCI_CLASS_MASK 0xffffffUL

/*
 * 在 pnpinfo 中查找真正的 PCI class 键。
 *
 * 必须做 token 边界检查：USB 设备的 pnpinfo 含 `devclass=0x09`，
 * 直接 strstr("class=0x") 会把 `deVclass=0x...` 误判为 PCI（实测 6 台 USB
 * 设备被误分）。因此要求前一个字符是空白或串首。
 */
static const char *find_pci_class_value(const char *pnpinfo)
{
    const char *p = pnpinfo;

    for (;;) {
        p = strstr(p, HWINFO_PCI_CLASS_PREFIX);
        if (p == NULL) {
            return NULL;
        }
        if (p == pnpinfo || p[-1] == ' ' || p[-1] == '\t') {
            return p + strlen(HWINFO_PCI_CLASS_PREFIX);
        }
        p++;
    }
}

void hwinfo_classify_pci(struct hwinfo_device *dev)
{
    const char *hex;
    char *end = NULL;
    unsigned long value;

    if (dev == NULL || dev->pnpinfo == NULL) {
        return;
    }
    hex = find_pci_class_value(dev->pnpinfo);
    if (hex == NULL) {
        return;
    }

    errno = 0;
    value = strtoul(hex, &end, 16);
    if (errno != 0 || end == hex || value > HWINFO_PCI_CLASS_MASK) {
        return;
    }
    dev->pci_class_code = (uint32_t)value;
    dev->has_pci_class = 1;
    dev->cls = HWINFO_DEV_PCI;
}
