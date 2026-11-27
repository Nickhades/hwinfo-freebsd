/*
 * amdgpu.c — AMDGPU 实时传感器（v3.5）。
 *
 * 有 libdrm_amdgpu 时用 /dev/dri/renderD128 查询 sensor/heap；否则 stub 降级。
 * 所有查询失败只清对应 has_* 标志，不把未初始化值传给 Rust。
 */
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include <sys/sysctl.h>

#include "hwinfo_common.h"

#ifdef HWINFO_HAVE_LIBDRM
#include <libdrm/amdgpu.h>
#include <libdrm/amdgpu_drm.h>
#endif

static void set_note(hwinfo_gpu_info_t *out, const char *note)
{
    (void)snprintf(out->note, sizeof(out->note), "%s", note);
}

static void fill_device_name(hwinfo_gpu_info_t *out)
{
    char parent[32];
    size_t len = sizeof(parent);

    if (sysctlbyname("dev.drmn.1.%parent", parent, &len, NULL, 0) == 0) {
        (void)snprintf(out->device_name, sizeof(out->device_name), "%s", parent);
    }
}

hwinfo_error_t hwinfo_gpu_read(hwinfo_gpu_info_t *out,
                               hwinfo_error_detail_t *err)
{
    hwinfo_err_ok(err);
    if (out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "out is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(out, 0, sizeof(*out));
    fill_device_name(out);
#ifdef HWINFO_HAVE_LIBDRM
    {
        uint32_t major = 0, minor = 0;
        uint32_t value = 0;
        amdgpu_device_handle dev = NULL;
        struct amdgpu_heap_info heap;
        int fd = open("/dev/dri/renderD128", O_RDWR);

        if (fd < 0) {
            set_note(out, "open /dev/dri/renderD128 failed");
            return HWINFO_OK;
        }
        if (amdgpu_device_initialize(fd, &major, &minor, &dev) != 0) {
            close(fd);
            set_note(out, "amdgpu_device_initialize failed");
            return HWINFO_OK;
        }
        out->present = 1;
        out->vendor = 1;
        (void)snprintf(out->name, sizeof(out->name), "AMD Radeon Graphics");
        if (amdgpu_query_sensor_info(dev, AMDGPU_INFO_SENSOR_GPU_TEMP,
                                     sizeof(value), &value) == 0) {
            out->temp_millicelsius = (int32_t)value;
            out->has_temp = 1;
        }
        if (amdgpu_query_sensor_info(dev, AMDGPU_INFO_SENSOR_GPU_LOAD,
                                     sizeof(value), &value) == 0) {
            out->load_pct = value;
            out->has_load = 1;
        }
        if (amdgpu_query_sensor_info(dev, AMDGPU_INFO_SENSOR_GFX_SCLK,
                                     sizeof(value), &value) == 0) {
            out->sclk_mhz = value;
            out->has_sclk = 1;
        }
        if (amdgpu_query_sensor_info(dev, AMDGPU_INFO_SENSOR_GFX_MCLK,
                                     sizeof(value), &value) == 0) {
            out->mclk_mhz = value;
            out->has_mclk = 1;
        }
        memset(&heap, 0, sizeof(heap));
        if (amdgpu_query_heap_info(dev, AMDGPU_GEM_DOMAIN_VRAM, 0, &heap) == 0) {
            out->vram_total_bytes = heap.heap_size;
            out->vram_used_bytes = heap.heap_usage;
            out->has_vram = 1;
        }
        amdgpu_device_deinitialize(dev);
        close(fd);
        if (!out->has_temp && !out->has_load && !out->has_vram) {
            out->present = 0;
            set_note(out, "AMDGPU initialized but no sensor readable");
        }
        return HWINFO_OK;
    }
#else
    set_note(out, "libdrm_amdgpu not available at build time");
    return HWINFO_OK;
#endif
}
