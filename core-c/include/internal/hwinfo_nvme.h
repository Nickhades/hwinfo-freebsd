/*
 * hwinfo_nvme.h — core-c NVMe 内部接口
 *
 * 统一出口：所有 admin 命令都经 hwinfo_nvme_admin()。
 * 注意：本机 nvmecontrol(8) 的 Identify Controller 用 cdw10=1（不是 CNS<<16），
 * 这是 FreeBSD 前端约定，实测 CNS<<16 会被控制器拒绝；此处保持一致。
 */
#ifndef HWINFO_NVME_H
#define HWINFO_NVME_H

#include <stddef.h>
#include <stdint.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/*
 * 从设备名推导控制器设备路径（nvme0 → /dev/nvme0）。
 * 只接受 "nvme" + 全数字后缀（排除 nvme0n1 这类命名空间设备）。
 */
hwinfo_error_t hwinfo_nvme_devpath(const hwinfo_device_t *dev, char *path,
                                   size_t path_len, hwinfo_error_detail_t *err);

/* 打开控制器设备，返回 fd；失败填 err。 */
hwinfo_error_t hwinfo_nvme_open_dev(const hwinfo_device_t *dev, int *out_fd,
                                    char *path, size_t path_len,
                                    hwinfo_error_detail_t *err);

/* 唯一的 admin passthrough 出口（NVME_PASSTHROUGH_CMD）。 */
hwinfo_error_t hwinfo_nvme_admin(int fd, uint8_t opc, uint32_t nsid,
                                 uint32_t cdw10, uint32_t cdw11, void *buf,
                                 uint32_t len, hwinfo_error_detail_t *err);

/* 4KB 对齐的 I/O 缓冲区（NVMe PRP 要求）。 */
void *hwinfo_nvme_buf_alloc(size_t len);
void hwinfo_nvme_buf_free(void *buf);

/* Identify Namespace（供 identify_ctrl.c 复用）。 */
hwinfo_error_t hwinfo_nvme_identify_ns(int fd, uint32_t nsid, void *ns_buf,
                                       hwinfo_error_detail_t *err);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_NVME_H */
