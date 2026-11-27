/*
 * addr.c — IP 地址枚举（core-c/src/net/addr.c）
 *
 * 与 ifaddrs.c 分开：接口（AF_LINK）与地址（AF_INET/AF_INET6）是两类数据，
 * 各自一套 C 数组 + free，Rust 侧按接口名归并。
 */
#include <sys/socket.h>
#include <sys/types.h>

#include <arpa/inet.h>
#include <ifaddrs.h>
#include <net/if.h>
#include <net/if_dl.h>
#include <netinet/in.h>

#include <errno.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_net.h"

struct address_list {
    hwinfo_net_address_t *items;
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

static void address_free_item(hwinfo_net_address_t *item)
{
    free((void *)item->ifname.data);
    free((void *)item->address.data);
}

static int address_push(struct address_list *list, const char *ifname,
                        const char *address, uint8_t family, uint8_t prefix)
{
    hwinfo_net_address_t *item;

    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 8 : list->capacity * 2;
        hwinfo_net_address_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    item = &list->items[list->count];
    memset(item, 0, sizeof(*item));
    if (dup_str(&item->ifname, ifname) != 0 ||
        dup_str(&item->address, address) != 0) {
        address_free_item(item);
        return -1;
    }
    item->family = family;
    item->prefix_len = prefix;
    list->count++;
    return 0;
}

static uint8_t prefix_from_ipv4(const struct sockaddr *netmask)
{
    const struct sockaddr_in *mask =
        (const struct sockaddr_in *)(const void *)netmask;
    uint32_t bits;
    uint8_t prefix = 0;

    if (mask == NULL) {
        return 0;
    }
    bits = ntohl(mask->sin_addr.s_addr);
    while ((bits & 0x80000000u) != 0) {
        prefix++;
        bits <<= 1;
    }
    return prefix;
}

static uint8_t prefix_from_ipv6(const struct sockaddr *netmask)
{
    const struct sockaddr_in6 *mask =
        (const struct sockaddr_in6 *)(const void *)netmask;
    uint8_t prefix = 0;
    int i;

    if (mask == NULL) {
        return 0;
    }
    for (i = 0; i < 16; i++) {
        unsigned char byte = mask->sin6_addr.s6_addr[i];
        unsigned char bit;

        for (bit = 0x80; bit != 0; bit >>= 1) {
            if ((byte & bit) == 0) {
                return prefix;
            }
            prefix++;
        }
    }
    return prefix;
}

static int compare_address(const void *lhs, const void *rhs)
{
    const hwinfo_net_address_t *a = lhs;
    const hwinfo_net_address_t *b = rhs;
    int by_name = strcmp(a->ifname.data, b->ifname.data);

    if (by_name != 0) {
        return by_name;
    }
    if (a->family != b->family) {
        return (int)a->family - (int)b->family;
    }
    return strcmp(a->address.data, b->address.data);
}

hwinfo_error_t hwinfo_net_addresses_enumerate(hwinfo_net_address_t **out_items,
                                              size_t *out_count,
                                              hwinfo_error_detail_t *err)
{
    struct address_list list = {NULL, 0, 0};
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
        char text[INET6_ADDRSTRLEN];
        uint8_t family;
        uint8_t prefix = 0;
        const void *source;

        if (ifa->ifa_addr == NULL) {
            continue;
        }
        if (ifa->ifa_addr->sa_family == AF_INET) {
            source = &((const struct sockaddr_in *)(const void *)ifa->ifa_addr)
                          ->sin_addr;
            if (inet_ntop(AF_INET, source, text, sizeof(text)) == NULL) {
                continue;
            }
            family = 4;
            prefix = prefix_from_ipv4(ifa->ifa_netmask);
        } else if (ifa->ifa_addr->sa_family == AF_INET6) {
            source = &((const struct sockaddr_in6 *)(const void *)ifa->ifa_addr)
                          ->sin6_addr;
            if (inet_ntop(AF_INET6, source, text, sizeof(text)) == NULL) {
                continue;
            }
            family = 6;
            prefix = prefix_from_ipv6(ifa->ifa_netmask);
        } else {
            continue;
        }
        if (address_push(&list, ifa->ifa_name, text, family, prefix) != 0) {
            result = HWINFO_ERR_NOMEM;
            hwinfo_err_set(err, result, errno, "address list allocation failed");
            break;
        }
    }

    freeifaddrs(head);

    if (result != HWINFO_OK) {
        hwinfo_net_addresses_free(list.items, list.count);
        return result;
    }
    if (list.count > 1) {
        qsort(list.items, list.count, sizeof(*list.items), compare_address);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_net_addresses_free(hwinfo_net_address_t *items, size_t count)
{
    size_t i;

    if (items == NULL) {
        return;
    }
    for (i = 0; i < count; i++) {
        address_free_item(&items[i]);
    }
    free(items);
}
