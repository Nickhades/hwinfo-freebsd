/*
 * cam_smart.c — ATA / SAT SMART 读取（core-c/src/storage/cam_smart.c）
 *
 * 设计（SSOT M7）：
 *   - 用 libcam（BSD-2-Clause，链接 -lcam）打开 /dev/adaX 或 /dev/daX；
 *     libcam 内部通过 CAMGETPASSTHRU 找到对应 pass 设备，**不硬编码 pass 编号**。
 *   - 先发 XPT_ATA_IO + ATA SMART READ DATA（0xB0/0xD0）。
 *   - ATA 失败时回退 ATA PASS-THROUGH(16)（SAT，USB 桥接盘常见）。
 *   - 属性原始值直接回传；温度只取属性 194 raw 低字节（摄氏）。
 */
#include <sys/types.h>

#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include <cam/cam.h>
#include <cam/cam_ccb.h>
#include <cam/cam_xpt.h>
#include <cam/ata/ata_all.h>
#include <cam/scsi/scsi_all.h>
#include <camlib.h>

#include "hwinfo_storage.h"

#define SMART_ATTR_TEMP 194
#define SMART_ATTR_HOURS 9
#define SMART_ATTR_REALLOC 5
#define SMART_ATTR_PENDING 197
#define SMART_ATTR_UNCORRECT 198
#define SMART_ATTR_CRC 199
#define SMART_ATTR_WEAR 233
#define SMART_ATTR_WEAR_ALT 241

static uint8_t smart_buffer[512] __attribute__((aligned(8)));

void hwinfo_storage_smart_reset(hwinfo_storage_smart_t *out)
{
    memset(out, 0, sizeof(*out));
    out->power_on_hours = UINT32_MAX;
    out->reallocated_sectors = UINT32_MAX;
    out->pending_sectors = UINT32_MAX;
    out->uncorrectable_sectors = UINT32_MAX;
    out->crc_errors = UINT32_MAX;
    out->wear_leveling = UINT32_MAX;
}

static int cam_ok(const union ccb *ccb)
{
    return (ccb->ccb_h.status & CAM_STATUS_MASK) == CAM_REQ_CMP;
}

static int ata_read_smart(struct cam_device *cam, char *why, size_t why_len)
{
    union ccb *ccb = cam_getccb(cam);

    if (ccb == NULL) {
        snprintf(why, why_len, "cam_getccb failed");
        return -1;
    }
    cam_fill_ataio(&ccb->ataio, 1, NULL, CAM_DIR_IN, 0, smart_buffer,
                   sizeof(smart_buffer), 5000);
    ccb->ataio.cmd.command = 0xb0; /* ATA SMART */
    ccb->ataio.cmd.features = 0xd0; /* SMART READ DATA */
    ccb->ataio.cmd.lba_low = 0x4f;
    ccb->ataio.cmd.lba_mid = 0xc2;
    ccb->ataio.cmd.lba_high = 0x00;
    if (cam_send_ccb(cam, ccb) < 0 || !cam_ok(ccb)) {
        snprintf(why, why_len, "ATA SMART status=0x%x (%s)",
                 (unsigned)ccb->ccb_h.status, cam_errbuf);
        cam_freeccb(ccb);
        return -1;
    }
    cam_freeccb(ccb);
    return 0;
}

/* ATA PASS-THROUGH(16)：SAT-4，协议 3=PIO Data-In，T_DIR=1，1 sector。 */
static int sat_read_smart(struct cam_device *cam, char *why, size_t why_len)
{
    union ccb *ccb = cam_getccb(cam);
    uint8_t *cdb;

    if (ccb == NULL) {
        snprintf(why, why_len, "cam_getccb failed");
        return -1;
    }
    cam_fill_csio(&ccb->csio, 1, NULL, CAM_DIR_IN, 0,
                  smart_buffer, sizeof(smart_buffer), 32, 16, 5000);
    cdb = ccb->csio.cdb_io.cdb_bytes;
    memset(cdb, 0, 16);
    cdb[0] = 0x85; /* ATA PASS-THROUGH (16) */
    cdb[1] = 0x06; /* PROTOCOL=3 (PIO Data-In) */
    cdb[2] = 0x09; /* T_DIR=1, T_LENGTH=1 sector */
    cdb[3] = 0xd0; /* features */
    cdb[4] = 0x00; /* sector count */
    cdb[5] = 0x4f; /* lba low */
    cdb[6] = 0xc2; /* lba mid */
    cdb[7] = 0x00; /* lba high */
    cdb[8] = 0x00; /* device */
    cdb[9] = 0xb0; /* ATA command */
    if (cam_send_ccb(cam, ccb) < 0 || !cam_ok(ccb)) {
        snprintf(why, why_len, "SAT SMART status=0x%x (%s)",
                 (unsigned)ccb->ccb_h.status, cam_errbuf);
        cam_freeccb(ccb);
        return -1;
    }
    cam_freeccb(ccb);
    return 0;
}

static void set_if_absent(uint32_t *field, uint32_t value)
{
    if (*field == UINT32_MAX) {
        *field = value;
    }
}

int hwinfo_storage_parse_smart(const uint8_t *buffer, hwinfo_storage_smart_t *out)
{
    int count = 0;
    int index;

    for (index = 0; index < 30; index++) {
        const uint8_t *attr = buffer + 2 + index * 12;
        uint32_t raw;
        uint8_t id = attr[0];

        if (id == 0) {
            continue;
        }
        raw = (uint32_t)attr[5] | ((uint32_t)attr[6] << 8) |
              ((uint32_t)attr[7] << 16) | ((uint32_t)attr[8] << 24);
        switch (id) {
        case SMART_ATTR_TEMP:
            out->has_temperature = 1;
            out->temperature_celsius = attr[5];
            break;
        case SMART_ATTR_HOURS:
            out->power_on_hours = raw;
            break;
        case SMART_ATTR_REALLOC:
            out->reallocated_sectors = raw;
            break;
        case SMART_ATTR_PENDING:
            out->pending_sectors = raw;
            break;
        case SMART_ATTR_UNCORRECT:
            out->uncorrectable_sectors = raw;
            break;
        case SMART_ATTR_CRC:
            out->crc_errors = raw;
            break;
        case SMART_ATTR_WEAR:
        case SMART_ATTR_WEAR_ALT:
            set_if_absent(&out->wear_leveling, raw);
            break;
        default:
            break;
        }
        count++;
    }
    return count;
}

hwinfo_error_t hwinfo_storage_read_smart(const char *device_name,
                                         hwinfo_storage_smart_t *out,
                                         hwinfo_error_detail_t *err)
{
    struct cam_device *cam;
    char path[64];
    char why[128];
    int written;
    int attributes;

    hwinfo_err_ok(err);
    if (device_name == NULL || out == NULL || device_name[0] == '\0' ||
        strchr(device_name, '/') != NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "invalid disk name (expect ada0/da0)");
        return HWINFO_ERR_INVALID_ARG;
    }
    hwinfo_storage_smart_reset(out);
    written = snprintf(path, sizeof(path), "/dev/%s", device_name);
    if (written < 0 || (size_t)written >= sizeof(path)) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "disk name too long");
        return HWINFO_ERR_INVALID_ARG;
    }

    errno = 0;
    cam = cam_open_device(path, O_RDONLY);
    if (cam == NULL) {
        int saved = errno;

        if (saved == EACCES || saved == EPERM) {
            if (geteuid() == 0) {
                hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, saved,
                               "CAM pass device unavailable to root");
                return HWINFO_ERR_UNSUPPORTED;
            }
            hwinfo_err_set(err, HWINFO_ERR_PERM, saved,
                           "open disk requires root for SMART");
            return HWINFO_ERR_PERM;
        }
        if (saved == ENOENT || saved == ENODEV || saved == ENXIO) {
            hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, saved,
                           "disk device not found");
            return HWINFO_ERR_NOT_FOUND;
        }
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, saved, "cam_open_device failed");
        return HWINFO_ERR_IOCTL;
    }

    why[0] = '\0';
    if (ata_read_smart(cam, why, sizeof(why)) != 0 &&
        sat_read_smart(cam, why, sizeof(why)) != 0) {
        cam_close_device(cam);
        hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, 0,
                       "SMART not supported (ATA and SAT both failed)");
        return HWINFO_ERR_UNSUPPORTED;
    }
    attributes = hwinfo_storage_parse_smart(smart_buffer, out);
    cam_close_device(cam);
    if (attributes == 0) {
        hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, 0,
                       "SMART data contains no attributes");
        return HWINFO_ERR_UNSUPPORTED;
    }
    out->supported = 1;
    out->enabled = 1;
    return HWINFO_OK;
}
