/*
 * protocol.c — 存储“物理接口 / 通道 / 协议”判定（v3.4）。
 *
 * 不打开 CAM 设备（/dev/pass0、/dev/xpt0 在本环境对 root 也 EPERM），
 * 而是：
 *   - nda/ada/mmcsd/cd 按内核盘名约定；
 *   - da* 通过 /dev/daN 的 DIOCGIDENT 与 dev.umass.N.%pnpinfo 的 sernum
 *     精确匹配到具体 umassN，再读 intprotocol（0x50=BOT、0x62=UASP）；
 *   - 只有一个 USB 盘且串号不可读时，才退化为“单盘假设”。
 * 所有结果都带 protocol_source，GUI 明确显示“sysctl/推断”，不假装 CAM。
 */
#include <sys/types.h>
#include <sys/disk.h>
#include <sys/ioctl.h>
#include <sys/sysctl.h>

#include <fcntl.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_storage.h"

struct umass_info {
    char serial[256];
    char pnpinfo[512];
};

static void copy_text(char *dst, size_t dst_len, const char *src)
{
    if (dst_len == 0) {
        return;
    }
    snprintf(dst, dst_len, "%s", src != NULL ? src : "");
}

static int read_sysctl_text(const char *name, char *buf, size_t len)
{
    size_t out_len = len;

    if (sysctlbyname(name, buf, &out_len, NULL, 0) != 0 || out_len == 0) {
        return -1;
    }
    buf[len - 1] = '\0';
    return 0;
}

static int parse_serial(const char *pnpinfo, char *out, size_t out_len)
{
    const char *start = strstr(pnpinfo, "sernum=\"");
    const char *end;

    if (start == NULL || out_len == 0) {
        return -1;
    }
    start += strlen("sernum=\"");
    end = strchr(start, '"');
    if (end == NULL || end == start) {
        return -1;
    }
    if ((size_t)(end - start) >= out_len) {
        return -1;
    }
    memcpy(out, start, (size_t)(end - start));
    out[end - start] = '\0';
    return 0;
}

static int collect_umass(struct umass_info *items, size_t max)
{
    int count = 0;

    for (int unit = 0; unit < 32 && (size_t)count < max; unit++) {
        char name[64];
        char pnpinfo[512];
        snprintf(name, sizeof(name), "dev.umass.%d.%%pnpinfo", unit);
        if (read_sysctl_text(name, pnpinfo, sizeof(pnpinfo)) != 0) {
            continue;
        }
        memset(&items[count], 0, sizeof(items[count]));
        copy_text(items[count].pnpinfo, sizeof(items[count].pnpinfo), pnpinfo);
        if (parse_serial(pnpinfo, items[count].serial,
                         sizeof(items[count].serial)) != 0) {
            items[count].serial[0] = '\0';
        }
        count++;
    }
    return count;
}

static int disk_serial(const char *disk_name, char *out, size_t out_len)
{
    char path[64];
    char ident[DISK_IDENT_SIZE];
    int fd;
    int rc;

    if (out_len == 0) {
        return -1;
    }
    out[0] = '\0';
    snprintf(path, sizeof(path), "/dev/%s", disk_name);
    fd = open(path, O_RDONLY);
    if (fd < 0) {
        return -1;
    }
    memset(ident, 0, sizeof(ident));
    rc = ioctl(fd, DIOCGIDENT, ident);
    close(fd);
    if (rc < 0) {
        return -1;
    }
    ident[sizeof(ident) - 1] = '\0';
    copy_text(out, out_len, ident);
    while (out[0] != '\0') {
        size_t used = strlen(out);
        if (used == 0 || (out[used - 1] != ' ' && out[used - 1] != '\n')) {
            break;
        }
        out[used - 1] = '\0';
    }
    return out[0] != '\0' ? 0 : -1;
}

static int find_umass(const char *disk_name, const struct umass_info *items,
                      int count)
{
    char serial[256];

    if (disk_serial(disk_name, serial, sizeof(serial)) == 0) {
        for (int i = 0; i < count; i++) {
            if (items[i].serial[0] != '\0' &&
                strcmp(serial, items[i].serial) == 0) {
                return i;
            }
        }
    }
    return count == 1 ? 0 : -1;
}

static void fill_usb(hwinfo_storage_disk_t *disk, const char *pnpinfo,
                     const char *source)
{
    copy_text(disk->physical, sizeof(disk->physical), "USB-A / Type-C");
    copy_text(disk->transport, sizeof(disk->transport), "USB");
    copy_text(disk->protocol_source, sizeof(disk->protocol_source), source);
    if (strstr(pnpinfo, "intprotocol=0x62") != NULL) {
        copy_text(disk->protocol, sizeof(disk->protocol), "UASP");
        copy_text(disk->protocol_note, sizeof(disk->protocol_note),
                  "USB Attached SCSI Protocol；支持多命令队列");
    } else if (strstr(pnpinfo, "intprotocol=0x50") != NULL) {
        copy_text(disk->protocol, sizeof(disk->protocol), "BOT");
        copy_text(disk->protocol_note, sizeof(disk->protocol_note),
                  "Bulk-Only Transport（老协议）；建议 UASP 硬盘盒");
    } else {
        copy_text(disk->protocol, sizeof(disk->protocol), "USB Mass Storage");
        copy_text(disk->protocol_note, sizeof(disk->protocol_note),
                  "BOT/UASP 未从描述符确认");
    }
}

static void fill_rule(hwinfo_storage_disk_t *disk, const char *physical,
                      const char *transport, const char *protocol,
                      const char *note)
{
    copy_text(disk->physical, sizeof(disk->physical), physical);
    copy_text(disk->transport, sizeof(disk->transport), transport);
    copy_text(disk->protocol, sizeof(disk->protocol), protocol);
    copy_text(disk->protocol_note, sizeof(disk->protocol_note), note);
    copy_text(disk->protocol_source, sizeof(disk->protocol_source), "name-rule");
}

void hwinfo_storage_protocol_fill(hwinfo_storage_disk_t *disk)
{
    struct umass_info umass[32];
    int umass_count;
    int matched;

    if (disk == NULL) {
        return;
    }
    memset(disk->physical, 0, sizeof(disk->physical));
    memset(disk->transport, 0, sizeof(disk->transport));
    memset(disk->protocol, 0, sizeof(disk->protocol));
    memset(disk->protocol_note, 0, sizeof(disk->protocol_note));
    memset(disk->protocol_source, 0, sizeof(disk->protocol_source));

    if (strncmp(disk->name, "nda", 3) == 0) {
        fill_rule(disk, "PCIe 插槽（M.2/U.2/AIC 视主板）", "PCIe", "NVMe",
                  "链路代际/宽度见 nvme 控制器 PCIe Link");
    } else if (strncmp(disk->name, "ada", 3) == 0) {
        fill_rule(disk, "SATA", "SATA 6Gbps", "AHCI",
                  "SATA 通道只能跑 AHCI，非 NVMe PCIe 通道");
    } else if (strncmp(disk->name, "cd", 2) == 0) {
        fill_rule(disk, "SATA", "SATA", "ATAPI", "光驱/ATAPI 设备");
    } else if (strncmp(disk->name, "mmcsd", 5) == 0) {
        fill_rule(disk, "SD/MMC", "SD", "SD", "SD/MMC 设备");
    } else if (strncmp(disk->name, "da", 2) == 0) {
        umass_count = collect_umass(umass, 32);
        matched = umass_count > 0 ? find_umass(disk->name, umass, umass_count)
                                  : -1;
        if (matched >= 0) {
            const char *source = umass[matched].serial[0] != '\0'
                                     ? "umass-serial"
                                     : "umass-single";
            fill_usb(disk, umass[matched].pnpinfo, source);
        } else if (umass_count > 1) {
            fill_rule(disk, "USB-A / Type-C", "USB", "USB Mass Storage",
                      "检测到多个 USB 盘但串号无法匹配；请用 diskinfo 核对");
            copy_text(disk->protocol_source, sizeof(disk->protocol_source),
                      "umass-ambiguous");
        } else {
            fill_rule(disk, "SAS/SATA 背板", "SAS/SCSI", "SCSI",
                      "CAM SCSI 盘；SATA 盘可挂在 SAS 控制器下");
        }
    } else {
        fill_rule(disk, "未知", "未知", "未知", "无法从当前内核信息判定");
        copy_text(disk->protocol_source, sizeof(disk->protocol_source), "none");
    }
}
