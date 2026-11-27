/*
 * protocol.c — 存储“物理接口 / 通道 / 协议”判定（v3.3）。
 *
 * 不打开 CAM 设备（普通用户也可用），基于 kern.disks 名字约定 + sysctl：
 *   - nda / ada / mmcsd / cd 的名字前缀；
 *   - da* 进一步看 dev.umass.0.%pnpinfo（USB Mass Storage）及其
 *     intprotocol（0x50=BOT、0x62=UASP），否则归 SAS/SCSI。
 * 该结果明确标注 best-effort；真实链路代际/宽度由 GUI 关联 nvme0 的 PCIe Link。
 */
#include <sys/types.h>
#include <sys/sysctl.h>

#include <stdio.h>
#include <string.h>

#include "hwinfo_storage.h"

static void copy_text(char *dst, size_t dst_len, const char *src)
{
    if (dst_len == 0) {
        return;
    }
    if (src == NULL) {
        dst[0] = '\0';
        return;
    }
    snprintf(dst, dst_len, "%s", src);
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

static int has_sysctl(const char *name)
{
    char buf[8];
    size_t len = sizeof(buf);
    return sysctlbyname(name, buf, &len, NULL, 0) == 0;
}

static void fill_nvme(hwinfo_storage_disk_t *disk)
{
    copy_text(disk->physical, sizeof(disk->physical),
              "PCIe 插槽（M.2/U.2/AIC 视主板）");
    copy_text(disk->transport, sizeof(disk->transport), "PCIe");
    copy_text(disk->protocol, sizeof(disk->protocol), "NVMe");
    copy_text(disk->protocol_note, sizeof(disk->protocol_note),
              "链路代际/宽度见 nvme 控制器 PCIe Link");
}

static void fill_ata(hwinfo_storage_disk_t *disk)
{
    copy_text(disk->physical, sizeof(disk->physical), "SATA");
    copy_text(disk->transport, sizeof(disk->transport), "SATA 6Gbps");
    copy_text(disk->protocol, sizeof(disk->protocol), "AHCI");
    copy_text(disk->protocol_note, sizeof(disk->protocol_note),
              "SATA 通道只能跑 AHCI，非 NVMe PCIe 通道");
}

static void fill_usb(hwinfo_storage_disk_t *disk, const char *pnpinfo)
{
    copy_text(disk->physical, sizeof(disk->physical), "USB-A / Type-C");
    copy_text(disk->transport, sizeof(disk->transport), "USB");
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

static void fill_scsi(hwinfo_storage_disk_t *disk)
{
    copy_text(disk->physical, sizeof(disk->physical), "SAS/SATA 背板");
    copy_text(disk->transport, sizeof(disk->transport), "SAS/SCSI");
    copy_text(disk->protocol, sizeof(disk->protocol), "SCSI");
    copy_text(disk->protocol_note, sizeof(disk->protocol_note),
              "CAM SCSI 盘；SATA 盘可挂在 SAS 控制器下");
}

void hwinfo_storage_protocol_fill(hwinfo_storage_disk_t *disk)
{
    char pnpinfo[256];

    if (disk == NULL) {
        return;
    }
    memset(disk->physical, 0, sizeof(disk->physical));
    memset(disk->transport, 0, sizeof(disk->transport));
    memset(disk->protocol, 0, sizeof(disk->protocol));
    memset(disk->protocol_note, 0, sizeof(disk->protocol_note));

    if (strncmp(disk->name, "nda", 3) == 0) {
        fill_nvme(disk);
    } else if (strncmp(disk->name, "ada", 3) == 0) {
        fill_ata(disk);
    } else if (strncmp(disk->name, "cd", 2) == 0) {
        copy_text(disk->physical, sizeof(disk->physical), "SATA");
        copy_text(disk->transport, sizeof(disk->transport), "SATA");
        copy_text(disk->protocol, sizeof(disk->protocol), "ATAPI");
    } else if (strncmp(disk->name, "mmcsd", 5) == 0) {
        copy_text(disk->physical, sizeof(disk->physical), "SD/MMC");
        copy_text(disk->transport, sizeof(disk->transport), "SD");
        copy_text(disk->protocol, sizeof(disk->protocol), "SD");
    } else if (strncmp(disk->name, "da", 2) == 0) {
        pnpinfo[0] = '\0';
        if (read_sysctl_text("dev.umass.0.%pnpinfo", pnpinfo,
                             sizeof(pnpinfo)) == 0) {
            fill_usb(disk, pnpinfo);
        } else if (has_sysctl("dev.mpr.0.%desc") ||
                   has_sysctl("dev.mps.0.%desc")) {
            fill_scsi(disk);
        } else {
            fill_scsi(disk);
        }
    } else {
        copy_text(disk->physical, sizeof(disk->physical), "未知");
        copy_text(disk->transport, sizeof(disk->transport), "未知");
        copy_text(disk->protocol, sizeof(disk->protocol), "未知");
        copy_text(disk->protocol_note, sizeof(disk->protocol_note),
                  "无法从当前内核信息判定接口/协议");
    }
}
