/*
 * temp.c — 温度传感器解码（core-c/src/sensors/temp.c）
 *
 * FreeBSD 的 sysctl 温度节点约定格式为 "IK"：int 值 = Kelvin * 10^prec。
 * 例如 raw=3246 → 324.6K → 51.45°C。极少数驱动用 "I" 直接报摄氏度。
 */
#include <string.h>

#include "hwinfo_sensors.h"

static double kelvin_to_celsius(int raw, int prec)
{
    double scale = 1.0;
    int i;

    for (i = 0; i < prec; i++) {
        scale *= 10.0;
    }
    return (double)raw / scale - 273.15;
}

int hwinfo_sensors_decode_temperature(const char *name, const char *fmt,
                                      const unsigned char *value,
                                      size_t value_len, double *out_value,
                                      const char **out_unit)
{
    int raw;

    if (fmt == NULL || value == NULL || out_value == NULL || out_unit == NULL) {
        return 0;
    }
    if (strcmp(fmt, "IK") == 0 && value_len >= sizeof(int)) {
        int prec = 1;

        memcpy(&raw, value, sizeof(raw));
        if (fmt[2] >= '0' && fmt[2] <= '9') {
            prec = fmt[2] - '0';
        }
        *out_value = kelvin_to_celsius(raw, prec);
        *out_unit = "C";
        return 1;
    }
    /* 退路：驱动直接以摄氏度整数上报（名称带 .temperature）。 */
    if (fmt[0] == 'I' && value_len >= sizeof(int) &&
        strstr(name, ".temperature") != NULL) {
        memcpy(&raw, value, sizeof(raw));
        *out_value = (double)raw;
        *out_unit = "C";
        return 1;
    }
    return 0;
}
