/*
 * cpu_load.c — kern.cp_times 逐核负载差分（非 root）。
 *
 * 契约：
 *   - 首次调用所有 core 的 load = -1，UI 显示 “-”，不伪造 0%；
 *   - 之后每次调用用上一次 tick 快照做差分；
 *   - 某个 core 的 tick 回绕时只把该 core 标记为 -1，其他 core 继续；
 *   - 全局 prev_times 用互斥锁保护，调用方即使多线程也安全。
 */
#include <errno.h>
#include <pthread.h>
#include <string.h>
#include <sys/resource.h>
#include <sys/sysctl.h>

#include "hwinfo_common.h"

static long prev_times[HWINFO_MAX_CORES][CPUSTATES];
static int first_sample = 1;
static pthread_mutex_t load_lock = PTHREAD_MUTEX_INITIALIZER;

hwinfo_error_t hwinfo_cpu_loads_read(hwinfo_cpu_loads_t *out,
                                     hwinfo_error_detail_t *err)
{
    long current[HWINFO_MAX_CORES][CPUSTATES];
    size_t len = sizeof(current);
    int rc;

    hwinfo_err_ok(err);
    if (out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "cpu loads output is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    memset(out, 0, sizeof(*out));
    for (uint32_t i = 0; i < HWINFO_MAX_CORES; i++) {
        out->loads[i] = -1.0f;
    }

    if (pthread_mutex_lock(&load_lock) != 0) {
        hwinfo_err_set(err, HWINFO_ERR_INTERNAL, errno, "cpu load mutex lock failed");
        return HWINFO_ERR_INTERNAL;
    }
    rc = sysctlbyname("kern.cp_times", current, &len, NULL, 0);
    if (rc != 0) {
        int saved = errno;
        pthread_mutex_unlock(&load_lock);
        hwinfo_err_set(err, HWINFO_ERR_INTERNAL, saved, "sysctl kern.cp_times failed");
        return HWINFO_ERR_INTERNAL;
    }
    if (len == 0 || len % (sizeof(long) * CPUSTATES) != 0) {
        pthread_mutex_unlock(&load_lock);
        hwinfo_err_set(err, HWINFO_ERR_INTERNAL, 0, "kern.cp_times has invalid length");
        return HWINFO_ERR_INTERNAL;
    }

    uint32_t count = (uint32_t)(len / (sizeof(long) * CPUSTATES));
    if (count > HWINFO_MAX_CORES) {
        count = HWINFO_MAX_CORES;
    }
    out->cpu_count = count;

    for (uint32_t cpu = 0; cpu < count; cpu++) {
        if (!first_sample) {
            unsigned long long total = 0;
            unsigned long long busy = 0;
            int wrapped = 0;
            for (int state = 0; state < CPUSTATES; state++) {
                long diff = current[cpu][state] - prev_times[cpu][state];
                if (diff < 0) {
                    wrapped = 1;
                    break;
                }
                total += (unsigned long long)diff;
                if (state != CP_IDLE) {
                    busy += (unsigned long long)diff;
                }
            }
            if (!wrapped && total > 0) {
                out->loads[cpu] = (float)busy * 100.0f / (float)total;
            }
        }
        memcpy(prev_times[cpu], current[cpu], sizeof(prev_times[cpu]));
    }
    first_sample = 0;
    pthread_mutex_unlock(&load_lock);
    return HWINFO_OK;
}
