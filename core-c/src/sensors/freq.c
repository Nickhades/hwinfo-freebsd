/*
 * freq.c — CPU/设备频率传感器解码（v2.5）。
 *
 * FreeBSD 的 dev.cpu.N.freq 单位 MHz，格式为整数（I/U）；只接受名称含
 * ".freq" 的整数节点，避免把 freq_levels 字符串当数值。
 */
#include <string.h>

#include "hwinfo_sensors.h"

int hwinfo_sensors_decode_frequency(const char *name, const char *fmt,
                                    const unsigned char *value,
                                    size_t value_len, double *out_value,
                                    const char **out_unit)
{
    unsigned int raw;

    if (name == NULL || fmt == NULL || value == NULL || out_value == NULL ||
        out_unit == NULL) {
        return 0;
    }
    {
        const char *suffix = strstr(name, ".freq");
        if (suffix == NULL || suffix[5] != '\0' || value_len < sizeof(raw)) {
            return 0;
        }
    }
    if (fmt[0] != 'I' && fmt[0] != 'U') {
        return 0;
    }
    memcpy(&raw, value, sizeof(raw));
    *out_value = (double)raw;
    *out_unit = "MHz";
    return 1;
}
