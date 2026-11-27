/*
 * volt.c — 电压传感器解码（core-c/src/sensors/volt.c）
 *
 * 说明：sysctl 电压节点的单位并不统一（有的 mV、有的 V），这里保持原始整数值、
 * 单位标 "V"，由上层决定展示精度；后续如需换算可按驱动/格式扩展。
 */
#include <string.h>

#include "hwinfo_sensors.h"

int hwinfo_sensors_decode_voltage(const char *name, const char *fmt,
                                  const unsigned char *value,
                                  size_t value_len, double *out_value,
                                  const char **out_unit)
{
    unsigned int raw;

    if (name == NULL || fmt == NULL || value == NULL || out_value == NULL ||
        out_unit == NULL) {
        return 0;
    }
    if (strstr(name, "volt") == NULL || value_len < sizeof(raw)) {
        return 0;
    }
    if (fmt[0] == 'I' || fmt[0] == 'U') {
        memcpy(&raw, value, sizeof(raw));
        *out_value = (double)raw;
        *out_unit = "V";
        return 1;
    }
    return 0;
}
