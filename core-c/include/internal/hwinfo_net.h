/*
 * hwinfo_net.h — core-c 网络内部接口
 */
#ifndef HWINFO_NET_H
#define HWINFO_NET_H

#include <net/if.h>
#include <net/if_var.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 用 getifaddrs 的 AF_LINK if_data 填充累计统计字段。 */
void hwinfo_net_stats_from_ifdata(const struct if_data *data,
                                  hwinfo_net_interface_t *out);

/* IOCTL 取接口 MTU；失败返回 0。 */
uint32_t hwinfo_net_if_mtu(const char *ifname);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_NET_H */
