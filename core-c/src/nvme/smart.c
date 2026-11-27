/*
 * smart.c — NVMe SMART/Health 读取（core-c/src/nvme/smart.c）
 *
 * Get Log Page（LID=0x02，SMART/Health），NSID 用 0xFFFFFFFF（控制器级）。
 * C 侧只取原始值：温度（Kelvin）、critical_warning 位掩码、磨损度等，
 * Kelvin→°C、位解包全部交给 Rust 侧，保证 C 只做“纯粹的数据获取”。
 */
#include <dev/nvme/nvme.h>

#include <sys/endian.h>

#include <string.h>

#include <unistd.h>

#include "hwinfo_nvme.h"

#define HWINFO_NVME_SMART_SIZE 512u
#define HWINFO_NVME_SMART_WORDS (HWINFO_NVME_SMART_SIZE / sizeof(uint32_t))

hwinfo_error_t hwinfo_nvme_read_smart(const hwinfo_device_t *dev,
                                      hwinfo_nvme_smart_t *out,
                                      hwinfo_error_detail_t *err)
{
    char path[64];
    void *buffer = NULL;
    hwinfo_error_t result;
    uint32_t numd;
    uint32_t cdw10;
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
    buffer = hwinfo_nvme_buf_alloc(HWINFO_NVME_SMART_SIZE);
    if (buffer == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0, "SMART buffer allocation failed");
        close(fd);
        return HWINFO_ERR_NOMEM;
    }

    numd = HWINFO_NVME_SMART_WORDS - 1u;
    cdw10 = (numd << 16) | NVME_LOG_HEALTH_INFORMATION;
    result = hwinfo_nvme_admin(fd, NVME_OPC_GET_LOG_PAGE,
                               NVME_GLOBAL_NAMESPACE_TAG, cdw10, 0, buffer,
                               HWINFO_NVME_SMART_SIZE, err);
    if (result == HWINFO_OK) {
        struct nvme_health_information_page *page = buffer;

        out->temperature_kelvin = (uint16_t)le16toh(page->temperature);
        out->available_spare = page->available_spare;
        out->available_spare_threshold = page->available_spare_threshold;
        out->percentage_used = page->percentage_used;
        out->critical_warning = page->critical_warning;
        out->data_units_read = (uint64_t)le64toh(page->data_units_read[0]);
        out->data_units_written = (uint64_t)le64toh(page->data_units_written[0]);
        out->host_read_commands = (uint64_t)le64toh(page->host_read_commands[0]);
        out->host_write_commands = (uint64_t)le64toh(page->host_write_commands[0]);
        out->power_cycles = (uint64_t)le64toh(page->power_cycles[0]);
        out->power_on_hours = (uint64_t)le64toh(page->power_on_hours[0]);
        out->unsafe_shutdowns = (uint64_t)le64toh(page->unsafe_shutdowns[0]);
        out->media_errors = (uint64_t)le64toh(page->media_errors[0]);
        out->warning_temp_time = (uint32_t)le32toh(page->warning_temp_time);
        out->error_temp_time = (uint32_t)le32toh(page->error_temp_time);
    }

    hwinfo_nvme_buf_free(buffer);
    close(fd);
    return result;
}
