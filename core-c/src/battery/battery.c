/*
 * battery.c — ACPI 电池采集（_BIX + _BST，v3.5）。
 *
 * 直接用 /dev/acpi 的 ACPIIO_BATT_GET_BIX / GET_BST，不 spawn acpiconf。
 * 容量若为 mAh，按设计/当前电压换算成 mWh；健康度 = last full / design。
 */
#include <sys/types.h>
#include <sys/ioctl.h>

#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include <dev/acpica/acpiio.h>

#include "hwinfo_common.h"

static uint32_t to_mwh(uint32_t capacity, uint32_t voltage_mv)
{
    if (voltage_mv == 0 || capacity == ACPI_BATT_UNKNOWN) {
        return 0;
    }
    return (uint32_t)(((uint64_t)capacity * voltage_mv) / 1000u);
}

hwinfo_error_t hwinfo_battery_read(hwinfo_battery_info_t *out,
                                   hwinfo_error_detail_t *err)
{
    union acpi_battery_ioctl_arg arg;
    int fd;
    uint32_t units;
    uint32_t voltage_mv;

    hwinfo_err_ok(err);
    if (out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "out is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(out, 0, sizeof(*out));
    out->rate_mw = -1;

    fd = open("/dev/acpi", O_RDONLY);
    if (fd < 0) {
        hwinfo_err_set(err, errno == EACCES ? HWINFO_ERR_PERM : HWINFO_ERR_NOT_FOUND,
                       errno, "open /dev/acpi failed");
        return errno == EACCES ? HWINFO_ERR_PERM : HWINFO_ERR_NOT_FOUND;
    }

    memset(&arg, 0, sizeof(arg));
    arg.unit = 0;
    if (ioctl(fd, ACPIIO_BATT_GET_BIX, &arg) < 0) {
        int saved = errno;
        close(fd);
        hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, saved,
                       "ACPI battery _BIX failed");
        return HWINFO_ERR_UNSUPPORTED;
    }
    units = arg.bix.units;
    out->design_mwh = units == ACPI_BIX_UNITS_MA
                          ? to_mwh(arg.bix.dcap, arg.bix.dvol)
                          : arg.bix.dcap;
    out->last_full_mwh = units == ACPI_BIX_UNITS_MA
                            ? to_mwh(arg.bix.lfcap, arg.bix.dvol)
                            : arg.bix.lfcap;
    out->design_voltage_mv = arg.bix.dvol;
    out->cycle_count = arg.bix.cycles;
    out->has_cycles = arg.bix.cycles != ACPI_BATT_UNKNOWN;
    (void)snprintf(out->model, sizeof(out->model), "%s", arg.bix.model);
    (void)snprintf(out->serial, sizeof(out->serial), "%s", arg.bix.serial);

    memset(&arg, 0, sizeof(arg));
    arg.unit = 0;
    if (ioctl(fd, ACPIIO_BATT_GET_BST, &arg) < 0) {
        int saved = errno;
        close(fd);
        hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, saved,
                       "ACPI battery _BST failed");
        return HWINFO_ERR_UNSUPPORTED;
    }
    voltage_mv = arg.bst.volt != ACPI_BATT_UNKNOWN ? arg.bst.volt
                                                   : out->design_voltage_mv;
    out->present_voltage_mv = arg.bst.volt;
    out->remaining_mwh = units == ACPI_BIX_UNITS_MA
                             ? to_mwh(arg.bst.cap, voltage_mv)
                             : arg.bst.cap;
    out->rate_mw = units == ACPI_BIX_UNITS_MA
                       ? (int32_t)to_mwh(arg.bst.rate, voltage_mv)
                       : (int32_t)arg.bst.rate;
    out->charging = (arg.bst.state & ACPI_BATT_STAT_CHARGING) != 0;
    out->critical = (arg.bst.state & ACPI_BATT_STAT_CRITICAL) != 0;
    out->present = out->design_mwh > 0 && out->last_full_mwh > 0;
    if (out->present && out->last_full_mwh > 0) {
        out->health_percent = (uint8_t)((uint64_t)out->last_full_mwh * 100u /
                                        out->design_mwh);
        out->has_health = 1;
    }
    if (out->present) {
        out->capacity_percent = (uint8_t)((uint64_t)out->remaining_mwh * 100u /
                                          out->last_full_mwh);
    }
    close(fd);
    if (!out->present) {
        hwinfo_err_set(err, HWINFO_ERR_UNSUPPORTED, 0,
                       "no usable battery info");
        return HWINFO_ERR_UNSUPPORTED;
    }
    return HWINFO_OK;
}
