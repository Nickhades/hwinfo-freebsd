/*
 * error.c — 错误详情构造（core-c/src/common/error.c）
 *
 * 契约（见 hwinfo_core.h）：
 *   - 每个可能失败的函数在入口把 err->code 置 HWINFO_OK；
 *   - err 允许为 NULL，实现必须判空；
 *   - message 必须是静态字符串，调用方不释放。
 */
#include "hwinfo_common.h"

void hwinfo_err_ok(hwinfo_error_detail_t *err)
{
    if (err == NULL) {
        return;
    }
    err->code = HWINFO_OK;
    err->sys_errno = 0;
    err->message = NULL;
}

void hwinfo_err_set(hwinfo_error_detail_t *err, hwinfo_error_t code,
                    int sys_errno, const char *message)
{
    if (err == NULL) {
        return;
    }
    err->code = code;
    err->sys_errno = sys_errno;
    err->message = message;
}
