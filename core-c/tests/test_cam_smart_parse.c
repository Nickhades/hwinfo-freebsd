/*
 * test_cam_smart_parse.c — ATA SMART 属性解析 Mock 测试（无硬件依赖）
 *
 * 构造 512 字节 SMART 数据（offset 2 起每条 12 字节）：
 *   ID 5 重映射=3，ID 9 通电小时=12345，ID 194 温度=33，
 *   ID 197 待定=2，ID 198 不可纠正=1，ID 199 CRC=7，ID 233 磨损=88。
 * 断言解析结果与哨兵行为；用于在无 SATA 硬件时覆盖解析路径。
 *
 * 编译（FreeBSD）：
 *   cc -std=c11 -Wall -Wextra -Werror -I core-c/include -I core-c/include/internal \
 *      core-c/src/common 下全部 .c  core-c/src/storage/cam_smart.c \
 *      core-c/tests/test_cam_smart_parse.c -o /tmp/test_cam_smart -lcam
 */
#include <stdio.h>
#include <string.h>

#include "hwinfo_core.h"
#include "hwinfo_storage.h"

static int failures;

#define CHECK(cond, msg)                                                       \
    do {                                                                       \
        if (!(cond)) {                                                         \
            printf("FAIL: %s\n", msg);                                         \
            failures++;                                                        \
        }                                                                      \
    } while (0)

static void put_attribute(uint8_t *buffer, int slot, uint8_t id, uint32_t raw)
{
    uint8_t *attr = buffer + 2 + slot * 12;

    attr[0] = id;
    attr[1] = 0x00; /* flags */
    attr[2] = 100;  /* value */
    attr[3] = 100;  /* worst */
    attr[5] = (uint8_t)(raw & 0xff);
    attr[6] = (uint8_t)((raw >> 8) & 0xff);
    attr[7] = (uint8_t)((raw >> 16) & 0xff);
    attr[8] = (uint8_t)((raw >> 24) & 0xff);
}

int main(void)
{
    uint8_t buffer[512];
    hwinfo_storage_smart_t smart;
    int count;

    memset(buffer, 0, sizeof(buffer));
    put_attribute(buffer, 0, 5, 3);
    put_attribute(buffer, 1, 9, 12345);
    put_attribute(buffer, 2, 194, 33);
    put_attribute(buffer, 3, 197, 2);
    put_attribute(buffer, 4, 198, 1);
    put_attribute(buffer, 5, 199, 7);
    put_attribute(buffer, 6, 233, 88);

    hwinfo_storage_smart_reset(&smart);
    count = hwinfo_storage_parse_smart(buffer, &smart);

    CHECK(count == 7, "应识别 7 条属性");
    CHECK(smart.has_temperature == 1, "应标记温度有效");
    CHECK(smart.temperature_celsius == 33, "温度应为 33°C");
    CHECK(smart.power_on_hours == 12345, "通电小时应为 12345");
    CHECK(smart.reallocated_sectors == 3, "重映射扇区应为 3");
    CHECK(smart.pending_sectors == 2, "待定扇区应为 2");
    CHECK(smart.uncorrectable_sectors == 1, "不可纠正扇区应为 1");
    CHECK(smart.crc_errors == 7, "CRC 错误应为 7");
    CHECK(smart.wear_leveling == 88, "磨损值应为 88");

    /* 空属性表：只保留哨兵，不应 panic */
    memset(buffer, 0, sizeof(buffer));
    hwinfo_storage_smart_reset(&smart);
    count = hwinfo_storage_parse_smart(buffer, &smart);
    CHECK(count == 0, "空表应返回 0 条属性");
    CHECK(smart.has_temperature == 0, "空表不应有温度");
    CHECK(smart.power_on_hours == UINT32_MAX, "缺失属性应保持哨兵");
    CHECK(smart.wear_leveling == UINT32_MAX, "缺失磨损应保持哨兵");

    /* 属性 241 作为磨损回退：233 缺失时取 241 */
    memset(buffer, 0, sizeof(buffer));
    put_attribute(buffer, 0, 241, 55);
    hwinfo_storage_smart_reset(&smart);
    count = hwinfo_storage_parse_smart(buffer, &smart);
    CHECK(count == 1, "241 属性应被识别");
    CHECK(smart.wear_leveling == 55, "磨损回退 241 应为 55");

    printf("test_cam_smart_parse: %s (failures=%d)\n",
           failures == 0 ? "PASS" : "FAIL", failures);
    return failures == 0 ? 0 : 1;
}
