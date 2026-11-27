/*
 * hwinfo_smbios.h — core-c SMBIOS 内部接口
 *
 * vendor 库（smbios-parser）只在本目录内使用；hwinfo_core.h 只暴露扁平结构体。
 */
#ifndef HWINFO_SMBIOS_H
#define HWINFO_SMBIOS_H

#include <stddef.h>
#include <stdint.h>

#include "hwinfo_common.h"
#include "smbios.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 读单个 kenv 变量；成功返回 0，失败/空值返回 -1。 */
int hwinfo_smbios_kenv_get(const char *name, char *buf, size_t buf_len);

/* 读 kenv 摘要（非 root 可用）；字段缺失保持原值。 */
hwinfo_error_t hwinfo_smbios_kenv_summary(hwinfo_smbios_info_t *info,
                                          hwinfo_error_detail_t *err);

/*
 * 定位 SMBIOS entry point 并读取全表（需要 root，/dev/mem）。
 *
 * 支持两条路径：
 *   1. hint.smbios.0.mem（FreeBSD 内核给出的 entry point 物理地址，v3 优先）；
 *   2. 传统地址扫描 0xF0000..0xFFFFF（_SM3_ 或 _SM_，兼容老机器）。
 * 成功时 *table = malloc(32 字节 entry 头 + 表数据)，可直接喂给
 * smbios_initialize()；调用方负责 free。
 */
hwinfo_error_t hwinfo_smbios_locate_table(uint8_t **table, size_t *table_len,
                                          uint8_t *major, uint8_t *minor,
                                          uint8_t *entry_point_type,
                                          hwinfo_error_detail_t *err);

/* 定长安全拷贝（NULL/空串安全，保证 NUL 结尾）。 */
void hwinfo_smbios_copy_string(char *dst, size_t dst_size, const char *src);

/* 各 Type 的字段提取（vendor Entry → 扁平结构）。 */
void hwinfo_smbios_fill_bios(hwinfo_smbios_info_t *info, const struct Entry *entry);
void hwinfo_smbios_fill_system(hwinfo_smbios_info_t *info, const struct Entry *entry);
void hwinfo_smbios_fill_board(hwinfo_smbios_info_t *info, const struct Entry *entry);
/* Type 17；返回 1 表示写入了一条（未安装槽位 installed=0 也会写入）。 */
int hwinfo_smbios_fill_memory(hwinfo_smbios_memory_t *out,
                              const struct Entry *entry);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_SMBIOS_H */
