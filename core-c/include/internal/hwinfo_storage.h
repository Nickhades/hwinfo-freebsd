/*
 * hwinfo_storage.h — 存储深度采集内部接口（CAM SMART）
 */
#ifndef HWINFO_STORAGE_H
#define HWINFO_STORAGE_H

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 填充磁盘的物理接口/总线/协议（sysctl + 名称推断；不打开 CAM 设备）。 */
void hwinfo_storage_protocol_fill(hwinfo_storage_disk_t *disk);

/* 把 SMART 属性原始值清零/置哨兵（0xFFFFFFFF）。 */
void hwinfo_storage_smart_reset(hwinfo_storage_smart_t *out);

/*
 * 解析 512 字节 ATA SMART 数据（属性区从 offset 2 开始，每 12 字节一条）。
 * 返回识别到的属性条数；供 CAM 读取路径与 C 单测共用（不属于公共 ABI）。
 */
int hwinfo_storage_parse_smart(const uint8_t *buffer,
                               hwinfo_storage_smart_t *out);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_STORAGE_H */
