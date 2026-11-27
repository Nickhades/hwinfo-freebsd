/*
 * hwinfo_common.h — core-c 内部公共工具（错误 / 字符串）
 *
 * 只允许 core-c 内部包含；不对外暴露。
 */
#ifndef HWINFO_COMMON_H
#define HWINFO_COMMON_H

#include <stddef.h>

#include "hwinfo_core.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 把错误详情置为成功；err 允许为 NULL。 */
void hwinfo_err_ok(hwinfo_error_detail_t *err);

/* 填充错误详情；err 允许为 NULL；message 必须是静态字符串。 */
void hwinfo_err_set(hwinfo_error_detail_t *err, hwinfo_error_t code,
                    int sys_errno, const char *message);

/* C 字符串 → hwinfo_str_t 借用视图。
 * s == NULL → {NULL, 0}；空串 → {s, 0}（data 非 NULL）。 */
hwinfo_str_t hwinfo_str_from_cstr(const char *s);

/* 深拷贝 C 字符串（用于 owned 设备）。
 * s == NULL → NULL；失败 → NULL（调用方需先判 src 是否为 NULL 以区分）。 */
char *hwinfo_str_dup(const char *s);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_COMMON_H */
