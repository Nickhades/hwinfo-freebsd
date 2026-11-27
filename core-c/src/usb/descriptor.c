/*
 * descriptor.c — USB 描述符/字符串提取（core-c/src/usb/descriptor.c）
 *
 * 拿不到字符串描述符时保持空串；Rust 侧统一兜底 "Unknown USB Device"。
 */
#include <stdint.h>
#include <string.h>

#include <libusb20.h>
#include <libusb20_desc.h>

#include "hwinfo_usb.h"

static void read_string(struct libusb20_device *device, uint8_t index,
                        char *buffer, size_t buffer_len)
{
    if (buffer == NULL || buffer_len == 0) {
        return;
    }
    buffer[0] = '\0';
    if (index == 0 || buffer_len < 2) {
        return;
    }
    if (libusb20_dev_req_string_simple_sync(device, index, buffer,
                                            (uint16_t)buffer_len) < 0) {
        buffer[0] = '\0';
        return;
    }
    buffer[buffer_len - 1] = '\0';
}

void hwinfo_usb_fill_device(struct libusb20_device *device,
                            hwinfo_usb_device_t *out)
{
    struct LIBUSB20_DEVICE_DESC_DECODED *desc;

    if (out == NULL) {
        return;
    }
    memset(out, 0, sizeof(*out));
    if (device == NULL) {
        return;
    }
    desc = libusb20_dev_get_device_desc(device);
    if (desc == NULL) {
        return; /* 无描述符：保留零值（Rust 侧兜底名称），不崩溃 */
    }
    out->bus = libusb20_dev_get_bus_number(device);
    out->address = libusb20_dev_get_address(device);
    out->vendor_id = desc->idVendor;
    out->product_id = desc->idProduct;
    out->class_code = desc->bDeviceClass;
    out->subclass = desc->bDeviceSubClass;
    out->protocol = desc->bDeviceProtocol;
    out->speed = (uint8_t)libusb20_dev_get_speed(device);

    /* 字符串描述符需要打开设备（root）；失败则保持空串 */
    if (libusb20_dev_open(device, 0) == 0) {
        read_string(device, desc->iManufacturer, out->manufacturer,
                    sizeof(out->manufacturer));
        read_string(device, desc->iProduct, out->product,
                    sizeof(out->product));
        read_string(device, desc->iSerialNumber, out->serial,
                    sizeof(out->serial));
        libusb20_dev_close(device);
    }
}
