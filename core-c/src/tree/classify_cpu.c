/*
 * classify_cpu.c — CPU 识别
 *
 * dd_name 形如 "cpu0" .. "cpu15"。注意不能用简单前缀匹配：
 * "cpufreq0" 同样以 "cpu" 开头，但它不是 CPU 设备。
 * 规则：前缀 "cpu" + 其后必须全是数字。
 */
#include <string.h>

#include "hwinfo_tree.h"

static int is_all_digits(const char *s)
{
    if (*s == '\0') {
        return 0;
    }
    for (; *s != '\0'; s++) {
        if (*s < '0' || *s > '9') {
            return 0;
        }
    }
    return 1;
}

void hwinfo_classify_cpu(struct hwinfo_device *dev)
{
    if (dev == NULL || dev->name == NULL) {
        return;
    }
    if (strncmp(dev->name, "cpu", 3) != 0) {
        return;
    }
    if (!is_all_digits(dev->name + 3)) {
        return;
    }
    dev->cls = HWINFO_DEV_CPU;
}
