/*
 * hwinfo_sensors.h — core-c 传感器内部接口
 *
 * 分类器只做「解释」：从 sysctl 名称/格式/值判断是否传感器，不参与发现。
 */
#ifndef HWINFO_SENSORS_H
#define HWINFO_SENSORS_H

#include <stddef.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/*
 * 温度解码。
 * - sysctl 格式 "IK"（int，Kelvin，10^prec 缩放）→ 摄氏度；
 * - 退路：名称含 ".temperature" 且值为 int（驱动直接给摄氏度）。
 * 返回 1 表示识别成功并填充 out_value/out_unit，0 表示不是温度传感器。
 */
int hwinfo_sensors_decode_temperature(const char *name, const char *fmt,
                                      const unsigned char *value,
                                      size_t value_len, double *out_value,
                                      const char **out_unit);

/* 风扇解码：整数 + 名称含 "fan" → RPM。返回 1 表示识别成功。 */
int hwinfo_sensors_decode_fan(const char *name, const char *fmt,
                              const unsigned char *value, size_t value_len,
                              double *out_value, const char **out_unit);

/* 频率解码：整数 + 名称含 ".freq" → MHz（dev.cpu.N.freq）。 */
int hwinfo_sensors_decode_frequency(const char *name, const char *fmt,
                                    const unsigned char *value,
                                    size_t value_len, double *out_value,
                                    const char **out_unit);

/* 电压解码：整数 + 名称含 "volt" → V。返回 1 表示识别成功。 */
int hwinfo_sensors_decode_voltage(const char *name, const char *fmt,
                                  const unsigned char *value,
                                  size_t value_len, double *out_value,
                                  const char **out_unit);

/* 标签选择：优先 OIDDESCR 描述，空则回退到 sysctl 名称。返回值不转移所有权。 */
const char *hwinfo_sensors_label(const char *desc, const char *name);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_SENSORS_H */
