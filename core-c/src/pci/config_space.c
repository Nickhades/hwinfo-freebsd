/*
 * config_space.c — PCI 配置空间读取与解析（core-c/src/pci/config_space.c）
 *
 * 不链接 libpci（GPL）：直接 ioctl(/dev/pci, PCIOCREAD)。
 * 注意：可用 fildes 必须是 O_RDWR；实测 root 下 O_RDONLY 也会 EPERM。
 * BAR 只解码地址/类型，不做「写全 1」大小探测（避免扰动在线设备）。
 */
#include <sys/types.h>

#include <sys/ioctl.h>
#include <sys/pciio.h>

#include <errno.h>
#include <fcntl.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>

#include "hwinfo_pci.h"

#define HWINFO_PCI_LOCATION_PREFIX "dbsf=pci"

int hwinfo_pci_open(hwinfo_error_detail_t *err)
{
    int fd = open("/dev/pci", O_RDWR);

    if (fd >= 0) {
        return fd;
    }
    if (errno == EACCES || errno == EPERM) {
        hwinfo_err_set(err, HWINFO_ERR_PERM, errno,
                       "open /dev/pci: root required");
    } else if (errno == ENOENT) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, errno, "/dev/pci missing");
    } else {
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno, "open /dev/pci failed");
    }
    return -1;
}

int hwinfo_pci_read(int fd, const hwinfo_pci_bdf_t *bdf, uint16_t offset,
                    uint8_t len, uint32_t *out_value,
                    hwinfo_error_detail_t *err)
{
    struct pci_io request;

    if (fd < 0 || bdf == NULL || out_value == NULL ||
        (len != 1 && len != 2 && len != 4)) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "bad PCI read args");
        return -1;
    }
    memset(&request, 0, sizeof(request));
    request.pi_sel.pc_domain = bdf->domain;
    request.pi_sel.pc_bus = bdf->bus;
    request.pi_sel.pc_dev = bdf->slot;
    request.pi_sel.pc_func = bdf->func;
    request.pi_reg = offset;
    request.pi_width = len;
    if (ioctl(fd, PCIOCREAD, &request) < 0) {
        if (errno == EACCES || errno == EPERM) {
            hwinfo_err_set(err, HWINFO_ERR_PERM, errno,
                           "PCIOCREAD: root required");
        } else {
            hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno, "PCIOCREAD failed");
        }
        return -1;
    }
    *out_value = request.pi_data;
    return 0;
}

/* 读 PCIe Link Status：从 capability 链表找 PCIe cap（ID=0x10）。 */
static void read_pcie_link(int fd, const hwinfo_pci_bdf_t *bdf,
                           hwinfo_pci_info_t *info,
                           hwinfo_error_detail_t *err)
{
    uint32_t command_status = 0;
    uint32_t cap_header = 0;
    unsigned int cap_offset;
    unsigned int guard = 0;
    uint8_t visited[256];

    memset(visited, 0, sizeof(visited));
    if (hwinfo_pci_read(fd, bdf, 0x04, 4, &command_status, err) != 0) {
        return;
    }
    /* status 寄存器 bit4 = capabilities list present */
    if (((command_status >> 16) & 0x10u) == 0) {
        return;
    }
    if (hwinfo_pci_read(fd, bdf, 0x34, 1, &cap_header, err) != 0) {
        return;
    }
    cap_offset = (unsigned int)(cap_header & 0xfcu);
    /* 边界 + 死循环保护：只允许 [0x40, 0xFC]，最多 32 个 cap，禁止回环。 */
    while (cap_offset >= 0x40 && cap_offset <= 0xfc && guard < 32 &&
           visited[cap_offset] == 0) {
        uint32_t header = 0;
        unsigned int id;
        unsigned int next;

        visited[cap_offset] = 1;
        guard++;
        if (hwinfo_pci_read(fd, bdf, (uint16_t)cap_offset, 2, &header, err) != 0) {
            return;
        }
        id = header & 0xffu;
        next = (header >> 8) & 0xffu;
        if (id == 0x10u && cap_offset + 0x14u <= 0x100u) {
            uint32_t link_status = 0;

            if (hwinfo_pci_read(fd, bdf, (uint16_t)(cap_offset + 0x12), 2,
                                &link_status, err) == 0) {
                info->has_pcie_link = 1;
                info->link_speed_code = (uint8_t)(link_status & 0x0fu);
                info->link_width = (uint8_t)((link_status >> 4) & 0x3fu);
            }
            return;
        }
        cap_offset = next & 0xfcu;
    }
}

hwinfo_error_t hwinfo_pci_read_config(uint32_t domain, uint8_t bus,
                                      uint8_t slot, uint8_t func,
                                      uint16_t offset, uint8_t len,
                                      uint32_t *out_value,
                                      hwinfo_error_detail_t *err)
{
    hwinfo_pci_bdf_t bdf;
    hwinfo_error_t result;
    int fd;

    hwinfo_err_ok(err);
    if (out_value == NULL || (len != 1 && len != 2 && len != 4) ||
        offset > 0xfffu) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "bad config read args");
        return HWINFO_ERR_INVALID_ARG;
    }
    bdf.domain = domain;
    bdf.bus = bus;
    bdf.slot = slot;
    bdf.func = func;
    fd = hwinfo_pci_open(err);
    if (fd < 0) {
        return err != NULL ? err->code : HWINFO_ERR_IOCTL;
    }
    result = hwinfo_pci_read(fd, &bdf, offset, len, out_value, err) == 0
                 ? HWINFO_OK
                 : (err != NULL ? err->code : HWINFO_ERR_IOCTL);
    close(fd);
    return result;
}

hwinfo_error_t hwinfo_pci_get_info(const hwinfo_device_t *dev,
                                   hwinfo_pci_info_t *out,
                                   hwinfo_error_detail_t *err)
{
    hwinfo_pci_bdf_t bdf;
    hwinfo_error_t result;
    uint32_t value = 0;
    int fd;
    int i;

    hwinfo_err_ok(err);
    if (dev == NULL || out == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "dev/out is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    if (hwinfo_device_class(dev) != HWINFO_DEV_PCI) {
        hwinfo_err_set(err, HWINFO_ERR_NOT_FOUND, 0, "not a PCI device");
        return HWINFO_ERR_NOT_FOUND;
    }
    result = hwinfo_pci_bdf_from_device(dev, &bdf, err);
    if (result != HWINFO_OK) {
        return result;
    }
    memset(out, 0, sizeof(*out));
    out->domain = bdf.domain;
    out->bus = bdf.bus;
    out->slot = bdf.slot;
    out->func = bdf.func;

    fd = hwinfo_pci_open(err);
    if (fd < 0) {
        return err != NULL ? err->code : HWINFO_ERR_IOCTL;
    }

    /* vendor/device @0x00；class/progif/subclass/revision @0x08 */
    if (hwinfo_pci_read(fd, &bdf, 0x00, 4, &value, err) == 0) {
        out->vendor_id = (uint16_t)(value & 0xffffu);
        out->device_id = (uint16_t)(value >> 16);
        if (hwinfo_pci_read(fd, &bdf, 0x08, 4, &value, err) == 0) {
            out->revision = (uint8_t)(value & 0xffu);
            out->class_code = (value >> 8) & 0x00ffffffu;
            snprintf(out->class_name, sizeof(out->class_name), "%s",
                     hwinfo_pci_class_name(out->class_code));
        }
    }
    /*
     * BAR 数量取决于 header type：
     *   0x00 普通设备 → 6 个 BAR；
     *   0x01 PCI-PCI bridge → 只有 2 个 BAR（0x18 起是 bus 号等，不能当 BAR）；
     *   其它（CardBus 等）→ 不解码。
     */
    uint32_t header_type_raw = 0;
    int bar_count = 0;
    if (hwinfo_pci_read(fd, &bdf, 0x0e, 1, &header_type_raw, err) == 0) {
        switch (header_type_raw & 0x7fu) {
        case 0x00:
            bar_count = 6;
            break;
        case 0x01:
            bar_count = 2;
            break;
        default:
            bar_count = 0;
            break;
        }
    }
    for (i = 0; i < bar_count; i++) {
        uint32_t raw = 0;

        if (hwinfo_pci_read(fd, &bdf, (uint16_t)(0x10 + i * 4), 4, &raw, err) !=
            0) {
            break;
        }
        hwinfo_pci_decode_bar(raw, &out->bars[i]);
        if (out->bars[i].present && out->bars[i].is_mem64 && i + 1 < bar_count) {
            uint32_t high = 0;

            if (hwinfo_pci_read(fd, &bdf, (uint16_t)(0x10 + (i + 1) * 4), 4,
                                &high, err) == 0) {
                out->bars[i].base |= (uint64_t)high << 32;
                i++; /* 高 32 位不是独立 BAR */
            }
        }
    }
    read_pcie_link(fd, &bdf, out, err);
    close(fd);
    return HWINFO_OK;
}
