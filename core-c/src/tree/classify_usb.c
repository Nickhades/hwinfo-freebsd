/*
 * classify_usb.c — USB 识别
 *
 * 依据 SSOT §4.2：dd_drivername 前缀匹配（umass/urtwn/usbhid 等）
 * + dd_pnpinfo 中 USB 特征兜底（vendor=/product= 的节点带 mode=host）。
 * 这是解释层：不用于“发现”设备，只给已有节点打标签。
 */
#include <string.h>

#include "hwinfo_tree.h"

static const char *const usb_driver_prefixes[] = {
    "usb",   "uhub",  "ugen",  "umass", "uaudio", "ukbd",  "ums",
    "urtwn", "urtw",  "run",   "cdce",  "axe",    "axge",  "ucom",
    "u3g",   "if_ure", "if_axe", "if_cdce", "muge", "urndis", "udav",
    "cue",   "kue",   "aue",   "rum",   "zyd",    "rsu",   "uath",
    "ulpt",  "umct",  "umodem", "uvisor", "uplcom", "uark", "ubsa",
    "ubser", "uftdi", NULL,
};

static int has_prefix(const char *s, const char *prefix)
{
    return strncmp(s, prefix, strlen(prefix)) == 0;
}

void hwinfo_classify_usb(struct hwinfo_device *dev)
{
    size_t i;

    if (dev == NULL) {
        return;
    }
    if (dev->driver != NULL) {
        for (i = 0; usb_driver_prefixes[i] != NULL; i++) {
            if (has_prefix(dev->driver, usb_driver_prefixes[i])) {
                dev->cls = HWINFO_DEV_USB;
                return;
            }
        }
    }
    if (dev->pnpinfo == NULL) {
        return;
    }
    /* 兜底：USB 设备节点的 pnpinfo 带 mode=host、bus=、hubaddr= 等键。 */
    if (strstr(dev->pnpinfo, "mode=host") != NULL ||
        strstr(dev->pnpinfo, "hubaddr=") != NULL) {
        dev->cls = HWINFO_DEV_USB;
    }
}
