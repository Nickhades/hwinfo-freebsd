/*
 * hwinfo_storage.h — 存储深度采集内部接口（CAM SMART）
 */
#ifndef HWINFO_STORAGE_H
#define HWINFO_STORAGE_H

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 把 SMART 属性原始值清零/置哨兵（0xFFFFFFFF）。 */
void hwinfo_storage_smart_reset(hwinfo_storage_smart_t *out);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_STORAGE_H */
