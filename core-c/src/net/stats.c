/*
 * stats.c — 网络接口统计与 MTU（core-c/src/net/stats.c）
 *
 * getifaddrs(3) 在 AF_LINK 条目上通过 ifa_data 暴露 struct if_data，
 * 已经包含收发包/字节/错误计数，无需按驱动去读 dev.<drv>.0.stats.*
 * （后者会硬编码驱动名，违反“不硬编码”约束）。
 */
#include <sys/ioctl.h>
#include <sys/socket.h>
#include <sys/types.h>

#include <net/if.h>

#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_net.h"

uint32_t hwinfo_net_if_mtu(const char *ifname)
{
    struct ifreq request;
    uint32_t mtu = 0;
    int fd;

    if (ifname == NULL) {
        return 0;
    }
    fd = socket(AF_INET, SOCK_DGRAM, 0);
    if (fd < 0) {
        return 0;
    }
    memset(&request, 0, sizeof(request));
    snprintf(request.ifr_name, sizeof(request.ifr_name), "%s", ifname);
    if (ioctl(fd, SIOCGIFMTU, &request) == 0) {
        mtu = (uint32_t)request.ifr_mtu;
    }
    close(fd);
    return mtu;
}

void hwinfo_net_stats_from_ifdata(const struct if_data *data,
                                  hwinfo_net_interface_t *out)
{
    if (data == NULL || out == NULL) {
        return;
    }
    out->rx_bytes = (uint64_t)data->ifi_ibytes;
    out->tx_bytes = (uint64_t)data->ifi_obytes;
    out->rx_packets = (uint64_t)data->ifi_ipackets;
    out->tx_packets = (uint64_t)data->ifi_opackets;
    out->rx_errors = (uint64_t)data->ifi_ierrors;
    out->tx_errors = (uint64_t)data->ifi_oerrors;
}
