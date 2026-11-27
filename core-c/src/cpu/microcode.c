/*
 * microcode.c — 通过 cpuctl MSR 读取实际加载的微码 revision（v2.1）。
 *
 * CPUID.01H.EBX[31:8] 在部分 AMD 平台上不可靠（实测本机每次调用高位漂移），
 * 因此这里走 FreeBSD cpuctl：MSR 0x8B 低 32 位是当前 CPU 的微码 revision。
 * 非 root 打开 /dev/cpuctl0 会 EACCES，调用方降级展示“需要 root”。
 */
#include <stddef.h>
#include <stdint.h>

#include <sys/cpuctl.h>
#include <sys/ioctl.h>

#include <errno.h>
#include <fcntl.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_common.h"

#define HWINFO_MSR_IA32_UCODE_REV 0x8b

hwinfo_error_t hwinfo_cpu_microcode(uint32_t *out_revision,
                                    hwinfo_error_detail_t *err)
{
    cpuctl_msr_args_t args;
    hwinfo_error_t result;
    int fd;

    hwinfo_err_ok(err);
    if (out_revision == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "out_revision is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_revision = 0;

    fd = open("/dev/cpuctl0", O_RDONLY);
    if (fd < 0) {
        int saved = errno;
        result = (saved == EACCES || saved == EPERM) ? HWINFO_ERR_PERM
                                                      : HWINFO_ERR_IOCTL;
        hwinfo_err_set(err, result, saved, "open /dev/cpuctl0 failed");
        return result;
    }

    memset(&args, 0, sizeof(args));
    args.msr = HWINFO_MSR_IA32_UCODE_REV;
    if (ioctl(fd, CPUCTL_RDMSR, &args) < 0) {
        int saved = errno;
        close(fd);
        result = (saved == EACCES || saved == EPERM) ? HWINFO_ERR_PERM
                                                      : HWINFO_ERR_IOCTL;
        hwinfo_err_set(err, result, saved, "CPUCTL_RDMSR 0x8b failed");
        return result;
    }
    close(fd);
    *out_revision = (uint32_t)(args.data & 0xFFFFFFFFu);
    return HWINFO_OK;
}
