/*
 * str.c — 字符串借用/深拷贝工具（core-c/src/common/str.c）
 */
#include <stdlib.h>
#include <string.h>

#include "hwinfo_common.h"

hwinfo_str_t hwinfo_str_from_cstr(const char *s)
{
    hwinfo_str_t out;

    if (s == NULL) {
        out.data = NULL;
        out.len = 0;
        return out;
    }
    out.data = s;
    out.len = strlen(s);
    return out;
}

char *hwinfo_str_dup(const char *s)
{
    size_t len;
    char *copy;

    if (s == NULL) {
        return NULL;
    }
    /* 自己实现，避免严格 C11 模式下 strdup 可见性差异。 */
    len = strlen(s);
    copy = malloc(len + 1);
    if (copy == NULL) {
        return NULL;
    }
    memcpy(copy, s, len + 1);
    return copy;
}
