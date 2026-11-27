/*
 * class_table.c — PCI Class Code → 名称数据表（core-c/src/pci/class_table.c）
 *
 * 数据表只做解释层（SSOT §1.2）：不参与设备发现，缺失的代码自动回退到
 * Base Class 名称，再回退到 "Unknown PCI device"。
 */
#include <stdint.h>

#include "hwinfo_pci.h"

const struct hwinfo_pci_class_entry hwinfo_pci_base_class_table[] = {
    {0x000000, "Unclassified device"},
    {0x010000, "Mass storage controller"},
    {0x020000, "Network controller"},
    {0x030000, "Display controller"},
    {0x040000, "Multimedia controller"},
    {0x050000, "Memory controller"},
    {0x060000, "Bridge"},
    {0x070000, "Communication controller"},
    {0x080000, "System peripheral"},
    {0x090000, "Input device controller"},
    {0x0a0000, "Docking station"},
    {0x0b0000, "Processor"},
    {0x0c0000, "Serial bus controller"},
    {0x0d0000, "Wireless controller"},
    {0x0e0000, "Intelligent I/O controller"},
    {0x0f0000, "Satellite controller"},
    {0x100000, "Encryption controller"},
    {0x110000, "Signal processing controller"},
    {0x120000, "Processing accelerator"},
    {0x130000, "Non-essential instrumentation"},
};

const size_t hwinfo_pci_base_class_table_count =
    sizeof(hwinfo_pci_base_class_table) / sizeof(hwinfo_pci_base_class_table[0]);

const struct hwinfo_pci_class_entry hwinfo_pci_class_table[] = {
    {0x010000, "SCSI storage controller"},
    {0x010100, "IDE interface"},
    {0x010400, "RAID bus controller"},
    {0x010600, "SATA controller"},
    {0x010601, "SATA controller (AHCI)"},
    {0x010700, "Serial Attached SCSI controller"},
    {0x010800, "Non-Volatile memory controller"},
    {0x010802, "NVM Express controller"},
    {0x020000, "Ethernet controller"},
    {0x020100, "Token Ring controller"},
    {0x028000, "Network controller"},
    {0x030000, "VGA compatible controller"},
    {0x030001, "XGA compatible controller"},
    {0x030200, "3D controller"},
    {0x040000, "Video controller"},
    {0x040100, "Audio controller"},
    {0x040300, "Audio device (HD Audio)"},
    {0x050000, "RAM controller"},
    {0x050100, "Flash controller"},
    {0x060000, "Host bridge"},
    {0x060100, "ISA bridge"},
    {0x060200, "EISA bridge"},
    {0x060300, "MicroChannel bridge"},
    {0x060400, "PCI bridge"},
    {0x060401, "PCI bridge (subtractive decode)"},
    {0x060500, "PCMCIA bridge"},
    {0x060600, "NuBus bridge"},
    {0x060700, "CardBus bridge"},
    {0x070000, "Serial controller"},
    {0x070001, "8250 serial controller"},
    {0x070002, "16450 serial controller"},
    {0x070003, "16550 serial controller"},
    {0x078000, "Communication controller"},
    {0x080000, "Programmable interrupt controller"},
    {0x080100, "DMA controller"},
    {0x080200, "Timer"},
    {0x080300, "Real-time clock"},
    {0x080400, "PCI hot-plug controller"},
    {0x080500, "SD host controller"},
    {0x080600, "IOMMU"},
    {0x090000, "Keyboard controller"},
    {0x090100, "Digitizer pen"},
    {0x090200, "Mouse controller"},
    {0x090300, "Scanner controller"},
    {0x0b0000, "Coprocessor"},
    {0x0c0000, "FireWire (IEEE 1394) controller"},
    {0x0c0300, "USB controller (UHCI)"},
    {0x0c0310, "USB controller (OHCI)"},
    {0x0c0320, "USB controller (EHCI)"},
    {0x0c0330, "USB controller (xHCI)"},
    {0x0c0380, "USB controller (other)"},
    {0x0c0400, "Fibre Channel controller"},
    {0x0c0500, "SMBus controller"},
    {0x0d0000, "Infrared controller"},
    {0x0d1000, "Consumer IR controller"},
    {0x0e0000, "Intelligent I/O controller"},
    {0x100000, "Network and computing encryption controller"},
    {0x120000, "Processing accelerator"},
    {0x130000, "Non-essential instrumentation"},
};

const size_t hwinfo_pci_class_table_count =
    sizeof(hwinfo_pci_class_table) / sizeof(hwinfo_pci_class_table[0]);
