/*
 * fan.c — 风扇转速传感器解码（core-c/src/sensors/fan.c）
 */
#include <string.h>

#include "hwinfo_sensors.h"

int hwinfo_sensors_decode_fan(const char *name, const char *fmt,
                              const unsigned char *value, size_t value_len,
                              double *out_value, const char **out_unit)
{
    unsigned int raw;

    if (name == NULL || fmt == NULL || value == NULL || out_value == NULL ||
        out_unit == NULL) {
        return 0;
    }
    if (strstr(name, "fan") == NULL || value_len < sizeof(raw)) {
        return 0;
    }
    if (fmt[0] == 'I' || fmt[0] == 'U') {
        memcpy(&raw, value, sizeof(raw));
        *out_value = (double)raw;
        *out_unit = "RPM";
        return 1;
    }
    return 0;
}
