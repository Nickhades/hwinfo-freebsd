/*
 * geom_topology.c — GEOM 拓扑（core-c/src/storage/geom_topology.c）
 *
 * 用 libgeom（BSD-3-Clause，链接 -lgeom）读取 provider 树：
 *   磁盘（DISK）→ 分区（PART）→ 标签（LABEL）。
 * 非 root 可读（数据来自内核 XML）；不硬编码设备名。
 *
 * 父子关系：provider 所属 geom 的消费者（lg_consumer）指向其父 provider。
 * 例如 nda0p1 属于 PART geom，PART geom 的 consumer 指向 nda0。
 */
#include <sys/queue.h>
#include <sys/types.h>

#include <errno.h>
#include <libgeom.h>
#include <stdlib.h>
#include <string.h>

#include "hwinfo_storage.h"

struct provider_list {
    hwinfo_storage_provider_t *items;
    size_t count;
    size_t capacity;
};

static void copy_name(char *dst, size_t dst_size, const char *src)
{
    if (dst == NULL || dst_size == 0 || src == NULL) {
        return;
    }
    strncpy(dst, src, dst_size - 1);
    dst[dst_size - 1] = '\0';
}

static void fill_provider(hwinfo_storage_provider_t *out,
                          const struct gprovider *provider)
{
    struct gconsumer *consumer = NULL;
    const char *class_name = NULL;

    memset(out, 0, sizeof(*out));
    if (provider == NULL) {
        return;
    }
    copy_name(out->name, sizeof(out->name), provider->lg_name);
    if (provider->lg_geom != NULL) {
        if (provider->lg_geom->lg_class != NULL) {
            class_name = provider->lg_geom->lg_class->lg_name;
        }
        consumer = LIST_FIRST(&provider->lg_geom->lg_consumer);
    }
    if (consumer != NULL && consumer->lg_provider != NULL) {
        copy_name(out->parent, sizeof(out->parent),
                  consumer->lg_provider->lg_name);
    }
    copy_name(out->class_name, sizeof(out->class_name), class_name);
    out->size_bytes = (uint64_t)provider->lg_mediasize;
    out->sectorsize = provider->lg_sectorsize;
    out->is_partition = (class_name != NULL && strcmp(class_name, "DISK") != 0)
                            ? 1u
                            : 0u;
}

static int list_push(struct provider_list *list,
                     const hwinfo_storage_provider_t *item)
{
    if (list->count == list->capacity) {
        size_t capacity = list->capacity == 0 ? 16 : list->capacity * 2;
        hwinfo_storage_provider_t *items =
            realloc(list->items, capacity * sizeof(*items));
        if (items == NULL) {
            return -1;
        }
        list->items = items;
        list->capacity = capacity;
    }
    list->items[list->count++] = *item;
    return 0;
}

static int compare_provider(const void *lhs, const void *rhs)
{
    const hwinfo_storage_provider_t *a = lhs;
    const hwinfo_storage_provider_t *b = rhs;

    return strcmp(a->name, b->name);
}

hwinfo_error_t hwinfo_storage_enumerate_providers(
    hwinfo_storage_provider_t **out_items, size_t *out_count,
    hwinfo_error_detail_t *err)
{
    struct provider_list list = {NULL, 0, 0};
    struct gmesh mesh;
    struct gclass *classp;
    struct ggeom *geomp;
    int saved;

    hwinfo_err_ok(err);
    if (out_items == NULL || out_count == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0,
                       "out_items/out_count is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    *out_items = NULL;
    *out_count = 0;
    memset(&mesh, 0, sizeof(mesh));

    if (geom_gettree(&mesh) != 0) {
        saved = errno;
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, saved, "geom_gettree failed");
        return HWINFO_ERR_IOCTL;
    }
    LIST_FOREACH(classp, &mesh.lg_class, lg_class) {
        LIST_FOREACH(geomp, &classp->lg_geom, lg_geom) {
            struct gprovider *provider;

            LIST_FOREACH(provider, &geomp->lg_provider, lg_provider) {
                hwinfo_storage_provider_t item;

                fill_provider(&item, provider);
                if (item.name[0] != '\0' && list_push(&list, &item) != 0) {
                    geom_deletetree(&mesh);
                    free(list.items);
                    hwinfo_err_set(err, HWINFO_ERR_NOMEM, 0,
                                   "GEOM provider list allocation failed");
                    return HWINFO_ERR_NOMEM;
                }
            }
        }
    }
    geom_deletetree(&mesh);

    if (list.count > 1) {
        qsort(list.items, list.count, sizeof(*list.items), compare_provider);
    }
    *out_items = list.items;
    *out_count = list.count;
    return HWINFO_OK;
}

void hwinfo_storage_providers_free(hwinfo_storage_provider_t *items,
                                   size_t count)
{
    (void)count;
    free(items);
}
