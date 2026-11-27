/*
 * walk.c — 设备树遍历（core-c/src/tree/walk.c）
 *
 * 并发模型（死规则）：
 *   devinfo_init() 取快照 → 递归遍历（libdevinfo 只提供直接子节点迭代）
 *   → 回调内逐设备 clone → devinfo_free()。
 *   devinfo 快照不是线程安全的；回调返回后不得再持有 dev 指针。
 */
#include <errno.h>
#include <string.h>

#include "hwinfo_tree.h"

struct walk_state {
    hwinfo_visit_fn cb;
    void *userdata;
    hwinfo_error_detail_t *err; /* 调用方 err，可为 NULL */
    hwinfo_error_t result;
    int stop;
};

static int visit_node(struct devinfo_dev *dd, void *arg)
{
    struct walk_state *st = arg;
    struct hwinfo_device view;
    hwinfo_error_detail_t cb_err;
    int rc;

    if (st->stop != 0) {
        return 1; /* 向上传播：终止本层及所有祖先层的迭代 */
    }

    hwinfo_device_view_from_devinfo(&view, dd);
    hwinfo_err_ok(&cb_err);
    rc = st->cb(&view, st->userdata, &cb_err);

    if (rc != 0) {
        st->stop = 1;
        /* 回调返回非零且填了错误 → 传播错误；只返回非零 → 正常提前停止。 */
        if (cb_err.code != HWINFO_OK) {
            st->result = cb_err.code;
            if (st->err != NULL) {
                *st->err = cb_err;
            }
        }
        return 1;
    }

    /* 递归子节点；子层要求停止时向上传播。 */
    if (devinfo_foreach_device_child(dd, visit_node, st) != 0) {
        return 1;
    }
    return 0;
}

hwinfo_error_t hwinfo_tree_walk(hwinfo_visit_fn cb, void *userdata,
                                hwinfo_error_detail_t *err)
{
    struct walk_state st;
    struct devinfo_dev *root;

    hwinfo_err_ok(err);
    if (cb == NULL) {
        hwinfo_err_set(err, HWINFO_ERR_INVALID_ARG, 0, "callback is NULL");
        return HWINFO_ERR_INVALID_ARG;
    }
    if (devinfo_init() != 0) {
        hwinfo_err_set(err, HWINFO_ERR_IOCTL, errno, "devinfo_init failed");
        return HWINFO_ERR_IOCTL;
    }

    root = devinfo_handle_to_device(DEVINFO_ROOT_DEVICE);
    memset(&st, 0, sizeof(st));
    st.cb = cb;
    st.userdata = userdata;
    st.err = err;
    st.result = HWINFO_OK;

    if (root == NULL) {
        st.result = HWINFO_ERR_INTERNAL;
        hwinfo_err_set(err, HWINFO_ERR_INTERNAL, 0, "devinfo root is NULL");
    } else {
        /* root0 是人工根节点；从它的子节点（nexus0 等）开始遍历。 */
        devinfo_foreach_device_child(root, visit_node, &st);
    }

    devinfo_free(); /* 快照在此失效：owned 数据必须已在回调中克隆 */
    return st.result;
}
