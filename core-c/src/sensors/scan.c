/*
 * scan.c — 传感器枚举（core-c/src/sensors/scan.c）
 *
 * 做法：用 FreeBSD 的 CTL_SYSCTL_NEXT 能力递归遍历 sysctl 树（不 spawn 子进程），
 * 先按名称筛候选（temperature/sensor/fan/volt），再取格式/描述/值，交由
 * temp.c / fan.c / volt.c 做类型判定，拼成扁平数组返回给 Rust。
 */
#include <sys/types.h>
#include <sys/sysctl.h>

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_sensors.h"

#define HWINFO_SYSCTL_NAME_MAX 1024
#define HWINFO_SYSCTL_FMT_MAX 64
#define HWINFO_SYSCTL_DESC_MAX 1024
#define HWINFO_SYSCTL_VALUE_MAX 256

struct sensor_list {
    hwinfo_sensor_t *items;
    size_t count;
    size_t capacity;
};

static int sensor_is_candidate(const char *name)
{
    return strstr(name, "temperature") != NULL || strstr(name, "sensor") != NULL ||
           strstr(name, "fan") != NULL || strstr(name, "volt") != NULL ||
           strstr(name, ".freq") != NULL;
}

/* 取当前 OID 的后继 OID。返回 1=成功，0=遍历结束，-1=错误。 */
static int next_oid(const int *cur, int cur_len, int *next, int *next_len)
{
    int q[CTL_MAXNAME + 2];
    int q_len;
    size_t out_len = CTL_MAXNAME * sizeof(int);

    q[0] = CTL_SYSCTL;
    q[1] = CTL_SYSCTL_NEXT;
    if (cur_len == 0) {
        q[2] = CTL_KERN;
        q_len = 3;
    } else {
        memcpy(q + 2, cur, (size_t)cur_len * sizeof(int));
        q_len = cur_len + 2;
    }
    if (sysctl(q, (u_int)q_len, next, &out_len, NULL, 0) < 0) {
        return errno == ENOENT ? 0 : -1;
    }
    *next_len = (int)(out_len / sizeof(int));
    return *next_len > 0 ? 1 : 0;
}

static int oid_name(const int *oid, int oid_len, char *buf, size_t buf_len)
{
    int q[CTL_MAXNAME + 2];
    size_t len = buf_len;

    q[0] = CTL_SYSCTL;
    q[1] = CTL_SYSCTL_NAME;
    memcpy(q + 2, oid, (size_t)oid_len * sizeof(int));
    if (sysctl(q, (u_int)(oid_len + 2), buf, &len, NULL, 0) < 0) {
        return -1;
    }
    if (len == 0 || len > buf_len) {
        return -1;
    }
    buf[buf_len - 1] = '\0';
    return 0;
}

/* OIDFMT 输出：前 4 字节是 kind，其后是格式字符串（如 "IK"）。 */
static int oid_fmt(const int *oid, int oid_len, char *fmt, size_t fmt_len)
{
    int q[CTL_MAXNAME + 2];
    unsigned char buf[HWINFO_SYSCTL_VALUE_MAX];
    size_t len = sizeof(buf);

    q[0] = CTL_SYSCTL;
    q[1] = CTL_SYSCTL_OIDFMT;
    memcpy(q + 2, oid, (size_t)oid_len * sizeof(int));
    if (sysctl(q, (u_int)(oid_len + 2), buf, &len, NULL, 0) < 0) {
        return -1;
    }
    if (len <= sizeof(unsigned int)) {
        return -1;
    }
    snprintf(fmt, fmt_len, "%s", (const char *)(buf + sizeof(unsigned int)));
    return 0;
}

static int oid_desc(const int *oid, int oid_len, char *buf, size_t buf_len)
{
    int q[CTL_MAXNAME + 2];
    size_t len = buf_len;

    q[0] = CTL_SYSCTL;
    q[1] = CTL_SYSCTL_OIDDESCR;
    memcpy(q + 2, oid, (size_t)oid_len * sizeof(int));
    if (sysctl(q, (u_int)(oid_len + 2), buf, &len, NULL, 0) < 0) {
        return -1;
    }
    buf[buf_len - 1] = '\0';
    return 0;
}

static int oid_value(const int *oid, int oid_len, unsigned char *buf,
                     size_t *len)
{
    return sysctl(oid, (u_int)oid_len, buf, len, NULL, 0) < 0 ? -1 : 0;
}

static int dup_str(hwinfo_str_t *out, const char *s)
{
    out->data = hwinfo_str_dup(s != NULL ? s : "");
    if (out->data == NULL) {
        return -1;
    }
    out->len = strlen(out->data);
    return 0;
}

static int list_push(struct sensor_list *list, const char *name,
                     const char *label, hwinfo_sensor_kind_t kind, double value,
                     const char *unit)
{
    hwinfo_sensor_t *item;

    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 16 : list->capacity * 2;
        hwinfo_sensor_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    item = &list->items[list->count];
    memset(item, 0, sizeof(*item));
    if (dup_str(&item->name, name) != 0 || dup_str(&item->label, label) != 0 ||
        dup_str(&item->unit, unit) != 0) {
        free((void *)item->name.data);
        free((void *)item->label.data);
        free((void *)item->unit.data);
        return -1;
    }
    item->kind = kind;
    item->value = value;
    list->count++;
    return 0;
}

static int compare_sensor(const void *lhs, const void *rhs)
{
    const hwinfo_sensor_t *a = lhs;
    const hwinfo_sensor_t *b = rhs;

    return strcmp(a->name.data, b->name.data);
}

hwinfo_error_t hwinfo_sensors_enumerate(hwinfo_sensor_t **out_items,
                                        size_t *out_count,
                                        hwinfo_error_detail_t *err)
{
    struct sensor_list list = {NULL, 0, 0};
    int current[CTL_MAXNAME];
    int next[CTL_MAXNAME];
    int current_len = 0;
    hwinfo_error_t result = HWINFO_OK;

    hwinfo_err_ok(err);
    if (out_items == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "out_items/out_count is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_items = NULL;
    *out_count = 0;

    for (;;) {
        int next_len = 0;
        char name[HWINFO_SYSCTL_NAME_MAX];
        char fmt[HWINFO_SYSCTL_FMT_MAX];
        char desc[HWINFO_SYSCTL_DESC_MAX];
        unsigned char value[HWINFO_SYSCTL_VALUE_MAX];
        size_t value_len = sizeof(value);
        const char *label;
        const char *unit = "";
        double numeric = 0.0;
        hwinfo_sensor_kind_t kind;
        int rc;

        rc = next_oid(current, current_len, next, &next_len);
        if (rc < 0) {
            int saved = errno;
            result = HWINFO_ERR_IOCTL;
            hwinfo_err_set(err, result, saved, "sysctl getnext failed");
            break;
        }
        if (rc == 0) {
            break;
        }
        current_len = next_len;
        memcpy(current, next, (size_t)next_len * sizeof(int));

        if (oid_name(current, current_len, name, sizeof(name)) != 0 ||
            !sensor_is_candidate(name) ||
            oid_fmt(current, current_len, fmt, sizeof(fmt)) != 0 ||
            oid_value(current, current_len, value, &value_len) != 0) {
            continue;
        }

        if (hwinfo_sensors_decode_temperature(name, fmt, value, value_len,
                                              &numeric, &unit)) {
            kind = HWINFO_SENSOR_TEMPERATURE;
        } else if (hwinfo_sensors_decode_fan(name, fmt, value, value_len,
                                             &numeric, &unit)) {
            kind = HWINFO_SENSOR_FAN;
        } else if (hwinfo_sensors_decode_voltage(name, fmt, value, value_len,
                                                 &numeric, &unit)) {
            kind = HWINFO_SENSOR_VOLTAGE;
        } else if (hwinfo_sensors_decode_frequency(name, fmt, value, value_len,
                                                   &numeric, &unit)) {
            kind = HWINFO_SENSOR_FREQUENCY;
        } else {
            continue;
        }

        label = name;
        if (oid_desc(current, current_len, desc, sizeof(desc)) == 0) {
            label = hwinfo_sensors_label(desc, name);
        }
        if (list_push(&list, name, label, kind, numeric, unit) != 0) {
            result = HWINFO_ERR_NOMEM;
            hwinfo_err_set(err, result, errno, "sensor list allocation failed");
            break;
        }
    }

    if (result != HWINFO_OK) {
        hwinfo_sensors_free(list.items, list.count);
        return result;
    }
    if (list.count > 1) {
        qsort(list.items, list.count, sizeof(*list.items), compare_sensor);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_sensors_free(hwinfo_sensor_t *items, size_t count)
{
    size_t i;

    if (items == NULL) {
        return;
    }
    for (i = 0; i < count; i++) {
        free((void *)items[i].name.data);
        free((void *)items[i].label.data);
        free((void *)items[i].unit.data);
    }
    free(items);
}
