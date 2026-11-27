/*
 * identify_ns.c — Identify Namespace（core-c/src/nvme/identify_ns.c）
 *
 * CDW10=0（CNS=Namespace）由 FreeBSD 前端约定直接放入低字节，
 * 与 nvmecontrol(8) 的 read_namespace_data() 保持一致。
 */
#include <dev/nvme/nvme.h>

#include "hwinfo_nvme.h"

hwinfo_error_t hwinfo_nvme_identify_ns(int fd, uint32_t nsid, void *ns_buf,
                                       hwinfo_error_detail_t *err)
{
    if (ns_buf == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "ns_buf is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    return hwinfo_nvme_admin(fd, NVME_OPC_IDENTIFY, nsid, 0, 0, ns_buf, 4096,
                             err);
}
