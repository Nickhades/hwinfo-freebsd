/*
 * ifaddrs.c — 网络接口枚举（core-c/src/net/ifaddrs.c）
 *
 * 全部 getifaddrs 解析留在 C 侧：Rust 永远不接触 sockaddr 链表。
 * 本文件只负责「接口」数组（名称/MAC/MTU/状态/统计）；IP 地址在 addr.c。
 */
#include <sys/socket.h>
#include <sys/types.h>

#include <ifaddrs.h>
#include <net/if.h>
#include <net/if_dl.h>
#include <net/if_var.h>

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_net.h"

struct interface_list {
    hwinfo_net_interface_t *items;
    size_t count;
    size_t capacity;
};

static int dup_str(hwinfo_str_t *out, const char *s)
{
    out->data = hwinfo_str_dup(s != NULL ? s : "");
    if (out->data == NULL) {
        return -1;
    }
    out->len = strlen(out->data);
    return 0;
}

static void interface_free_item(hwinfo_net_interface_t *item)
{
    free((void *)item->name.data);
    free((void *)item->mac.data);
}

static int interface_push(struct interface_list *list, const char *name)
{
    hwinfo_net_interface_t *item;

    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 8 : list->capacity * 2;
        hwinfo_net_interface_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    item = &list->items[list->count];
    memset(item, 0, sizeof(*item));
    if (dup_str(&item->name, name) != 0 || dup_str(&item->mac, "") != 0) {
        interface_free_item(item);
        return -1;
    }
    list->count++;
    return 0;
}

static int compare_interface(const void *lhs, const void *rhs)
{
    const hwinfo_net_interface_t *a = lhs;
    const hwinfo_net_interface_t *b = rhs;

    return strcmp(a->name.data, b->name.data);
}

hwinfo_error_t hwinfo_net_interfaces_enumerate(
    hwinfo_net_interface_t **out_items, size_t *out_count,
    hwinfo_error_detail_t *err)
{
    struct interface_list list = {NULL, 0, 0};
    struct ifaddrs *head = NULL;
    struct ifaddrs *ifa;
    hwinfo_error_t result = HWINFO_OK;

    hwinfo_err_ok(err);
    if (out_items == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "out_items/out_count is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_items = NULL;
    *out_count = 0;

    if (getifaddrs(&head) != 0) {
        int saved = errno;
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, saved, "getifaddrs failed");
        return HWINFO_ERR_IOCTL;
    }

    for (ifa = head; ifa != NULL; ifa = ifa->ifa_next) {
        struct sockaddr_dl *link;
        hwinfo_net_interface_t *item;
        size_t i;
        int duplicate = 0;
        char mac[32];

        if (ifa->ifa_addr == NULL || ifa->ifa_addr->sa_family != AF_LINK) {
            continue;
        }
        for (i = 0; i < list.count; i++) {
            if (strcmp(list.items[i].name.data, ifa->ifa_name) == 0) {
                duplicate = 1;
                break;
            }
        }
        if (duplicate) {
            continue;
        }
        if (interface_push(&list, ifa->ifa_name) != 0) {
            result = HWINFO_ERR_NOMEM;
            hwinfo_err_set(err, result, errno, "interface list allocation failed");
            break;
        }
        item = &list.items[list.count - 1];
        link = (struct sockaddr_dl *)(void *)ifa->ifa_addr;
        mac[0] = '\0';
        if (link->sdl_alen == 6) {
            const unsigned char *address = (const unsigned char *)LLADDR(link);

            snprintf(mac, sizeof(mac), "%02x:%02x:%02x:%02x:%02x:%02x",
                     address[0], address[1], address[2], address[3],
                     address[4], address[5]);
        }
        free((void *)item->mac.data);
        item->mac.data = NULL;
        item->mac.len = 0;
        if (dup_str(&item->mac, mac) != 0) {
            result = HWINFO_ERR_NOMEM;
            hwinfo_err_set(err, result, errno, "mac string allocation failed");
            break;
        }
        item->mtu = hwinfo_net_if_mtu(ifa->ifa_name);
        item->flags = (uint32_t)ifa->ifa_flags;
        item->up = (ifa->ifa_flags & IFF_UP) != 0;
        item->running = (ifa->ifa_flags & IFF_RUNNING) != 0;
        if (ifa->ifa_data != NULL) {
            hwinfo_net_stats_from_ifdata(
                (const struct if_data *)(const void *)ifa->ifa_data, item);
        }
    }

    freeifaddrs(head);

    if (result != HWINFO_OK) {
        hwinfo_net_interfaces_free(list.items, list.count);
        return result;
    }
    if (list.count > 1) {
        qsort(list.items, list.count, sizeof(*list.items), compare_interface);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_net_interfaces_free(hwinfo_net_interface_t *items, size_t count)
{
    size_t i;

    if (items == NULL) {
        return;
    }
    for (i = 0; i < count; i++) {
        interface_free_item(&items[i]);
    }
    free(items);
}
