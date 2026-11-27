/*
 * describe.c — 传感器可读标签（core-c/src/sensors/describe.c）
 */
#include <string.h>

#include "hwinfo_sensors.h"

const char *hwinfo_sensors_label(const char *desc, const char *name)
{
    if (desc != NULL && desc[0] != '\0') {
        return desc;
    }
    return name != NULL ? name : "";
}
