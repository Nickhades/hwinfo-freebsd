/*
 * identify_ctrl.c — Identify Controller + 精简信息回传
 * （core-c/src/nvme/identify_ctrl.c）
 *
 * 4096 字节的 nvme_controller_data 不跨 FFI：在 C 侧解包成
 * hwinfo_nvme_controller_info_t（型号/序列/固件/命名空间信息）。
 *
 * 注意：FreeBSD 的 nvmecontrol(8) 对 Identify Controller 使用 cdw10=1
 * （不是 NVMe 规范的 CNS<<16），实测 CNS<<16 被控制器拒绝，此处保持一致。
 */
#include <dev/nvme/nvme.h>

#include <sys/endian.h>

#include <stdint.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_nvme.h"

/* 拷贝 NVMe 空格填充字符串，去掉尾部空格/NUL 并保证 NUL 结尾。 */
static void copy_nvme_string(char *dst, size_t dst_size, const uint8_t *src,
                             size_t src_len)
{
    size_t n = 0;

    while (n < src_len && n + 1 < dst_size) {
        dst[n] = (char)src[n];
        n++;
    }
    dst[n] = '\0';
    while (n > 0 && (dst[n - 1] == ' ' || dst[n - 1] == '\0')) {
        dst[--n] = '\0';
    }
}

hwinfo_error_t hwinfo_nvme_read_info(const hwinfo_device_t *dev,
                                     hwinfo_nvme_controller_info_t *out,
                                     hwinfo_error_detail_t *err)
{
    char path[64];
    void *controller_buf = NULL;
    void *namespace_buf = NULL;
    hwinfo_error_t result;
    hwinfo_error_detail_t ignored;
    int fd = -1;

    hwinfo_err_ok(err);
    if (dev == NULL || out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "dev/out is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(out, 0, sizeof(*out));

    result = hwinfo_nvme_open_dev(dev, &fd, path, sizeof(path), err);
    if (result != HWINFO_OK) {
        return result;
    }
    controller_buf = hwinfo_nvme_buf_alloc(4096);
    namespace_buf = hwinfo_nvme_buf_alloc(4096);
    if (controller_buf == NULL || namespace_buf == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0, "NVMe buffer allocation failed");
        result = HWINFO_ERR_NOMEM;
        goto out;
    }

    result = hwinfo_nvme_admin(fd, NVME_OPC_IDENTIFY, 0, 1, 0, controller_buf,
                               4096, err);
    if (result != HWINFO_OK) {
        goto out;
    }
    {
        struct nvme_controller_data *data = controller_buf;

        copy_nvme_string(out->model, sizeof(out->model), data->mn,
                         NVME_MODEL_NUMBER_LENGTH);
        copy_nvme_string(out->serial, sizeof(out->serial), data->sn,
                         NVME_SERIAL_NUMBER_LENGTH);
        copy_nvme_string(out->firmware, sizeof(out->firmware), data->fr,
                         NVME_FIRMWARE_REVISION_LENGTH);
        out->namespace_count = (uint32_t)le32toh(data->nn);
    }

    /* 命名空间信息取第一命名空间；失败不致命（部分控制器延迟枚举）。 */
    hwinfo_err_ok(&ignored);
    if (hwinfo_nvme_identify_ns(fd, 1, namespace_buf, &ignored) == HWINFO_OK) {
        struct nvme_namespace_data *ns = namespace_buf;
        uint64_t nsze = (uint64_t)le64toh(ns->nsze);
        unsigned int flbas = (unsigned int)(ns->flbas & 0x0fu);
        uint32_t lbaf = (uint32_t)le32toh(ns->lbaf[flbas]);
        unsigned int lbads = (lbaf >> 16) & 0xffu;

        out->namespace_id = 1;
        if (lbads < 32u) {
            out->sector_size = 1u << lbads;
            if (out->sector_size != 0u &&
                nsze <= UINT64_MAX / out->sector_size) {
                out->namespace_size = nsze * out->sector_size;
            }
        }
    }
    result = HWINFO_OK;

out:
    hwinfo_nvme_buf_free(controller_buf);
    hwinfo_nvme_buf_free(namespace_buf);
    close(fd);
    return result;
}
