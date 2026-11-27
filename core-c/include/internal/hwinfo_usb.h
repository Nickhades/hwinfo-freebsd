/*
 * hwinfo_usb.h — core-c USB 内部接口
 */
#ifndef HWINFO_USB_H
#define HWINFO_USB_H

#include <libusb20.h>

#include "hwinfo_common.h"

#ifdef __cplusplus
extern "C" {
#endif

/* 从 libusb20 设备填充扁平结构（描述符 + 字符串）。 */
void hwinfo_usb_fill_device(struct libusb20_device *pdev,
                            hwinfo_usb_device_t *out);

#ifdef __cplusplus
}
#endif

#endif /* HWINFO_USB_H */
