/*
 * passthrough.c — NVMe admin passthrough 唯一出口（core-c/src/nvme/passthrough.c）
 *
 * 所有命令（Identify Controller/Namespace、SMART Log）都经 hwinfo_nvme_admin()。
 * 缓冲区用 4KB 对齐的 aligned_alloc，满足 PRP 对齐要求。
 */
#include <dev/nvme/nvme.h>

#include <sys/endian.h>
#include <sys/ioctl.h>

#include <errno.h>
#include <fcntl.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_nvme.h"

void *hwinfo_nvme_buf_alloc(size_t len)
{
    size_t size = (len + 4095u) & ~(size_t)4095u;
    void *buf;

    if (size < 4096u) {
        size = 4096u;
    }
    buf = aligned_alloc(4096u, size);
    if (buf != NULL) {
        memset(buf, 0, size);
    }
    return buf;
}

void hwinfo_nvme_buf_free(void *buf)
{
    free(buf);
}

hwinfo_error_t hwinfo_nvme_open_dev(const hwinfo_device_t *dev, int *out_fd,
                                    char *path, size_t path_len,
                                    hwinfo_error_detail_t *err)
{
    hwinfo_error_t result;
    int fd;

    hwinfo_err_ok(err);
    if (out_fd == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "out_fd is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    result = hwinfo_nvme_devpath(dev, path, path_len, err);
    if (result != HWINFO_OK) {
        return result;
    }
    fd = open(path, O_RDONLY);
    if (fd < 0) {
        if (errno == EACCES || errno == EPERM) {
            hwinfo_err_set(err, HWINFO_ERR_PERM, errno,
                           "open NVMe device: root required");
        } else if (errno == ENOENT) {
            hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, errno,
                           "NVMe device node missing");
        } else {
            hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno,
                           "open NVMe device failed");
        }
        return err != NULL ? err->code : HWINFO_ERR_IOCTL;
    }
    *out_fd = fd;
    return HWINFO_OK;
}

hwinfo_error_t hwinfo_nvme_admin(int fd, uint8_t opc, uint32_t nsid,
                                 uint32_t cdw10, uint32_t cdw11, void *buf,
                                 uint32_t len, hwinfo_error_detail_t *err)
{
    struct nvme_pt_command command;

    hwinfo_err_ok(err);
    if (fd < 0 || buf == NULL || len == 0) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "bad NVMe command args");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(&command, 0, sizeof(command));
    command.cmd.opc = opc;
    command.cmd.nsid = htole32(nsid);
    command.cmd.cdw10 = htole32(cdw10);
    command.cmd.cdw11 = htole32(cdw11);
    command.buf = buf;
    command.len = len;
    command.is_read = 1;
    if (ioctl(fd, NVME_PASSTHROUGH_CMD, &command) < 0) {
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno,
                       "NVME_PASSTHROUGH_CMD failed");
        return HWINFO_ERR_IOCTL;
    }
    if (nvme_completion_is_error(&command.cpl)) {
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, 0,
                       "NVMe command returned error status");
        return HWINFO_ERR_IOCTL;
    }
    return HWINFO_OK;
}
