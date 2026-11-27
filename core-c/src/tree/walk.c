/*
 * walk.c — 设备树遍历（core-c/src/tree/walk.c）
 *
 * 并发模型（死规则）：
 *   devinfo_init() 取快照 → 递归遍历（libdevinfo 只提供直接子节点迭代）
 *   → 回调内逐设备 clone → devinfo_free()。
 *   devinfo 快照不是线程安全的；回调返回后不得再持有 dev 指针。
 *
 * 树的父子关系：遍历时给每个节点分配稳定序号，并把父序号/深度写进
 * 借用视图；回调内立即 clone 成 owned 数据，Rust 侧据此重建真实树。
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
    int next_index;
};

struct child_ctx {
    struct walk_state *st;
    int parent_index;
    int depth;
};

static int visit_node(struct devinfo_dev *dd, void *arg)
{
    struct child_ctx *ctx = arg;
    struct walk_state *st = ctx->st;
    struct hwinfo_device view;
    hwinfo_error_detail_t cb_err;
    struct child_ctx children;
    int my_index;
    int rc;

    if (st->stop != 0) {
        return 1; /* 向上传播：终止本层及所有祖先层的迭代 */
    }

    my_index = st->next_index++;
    hwinfo_device_view_from_devinfo(&view, dd);
    view.parent_index = ctx->parent_index;
    view.depth = ctx->depth;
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
    children.st = st;
    children.parent_index = my_index;
    children.depth = ctx->depth + 1;
    if (devinfo_foreach_device_child(dd, visit_node, &children) != 0) {
        return 1;
    }
    return 0;
}

hwinfo_error_t hwinfo_tree_walk(hwinfo_visit_fn cb, void *userdata,
                                hwinfo_error_detail_t *err)
{
    struct walk_state st;
    struct child_ctx roots;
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
    st.next_index = 0;

    if (root == NULL) {
        st.result = HWINFO_ERR_INTERNAL;
        hwinfo_err_set(err, HWINFO_ERR_INTERNAL, 0, "devinfo root is NULL");
    } else {
        /* root0 是人工根节点；其直接子节点为 depth=0、parent=-1。 */
        roots.st = &st;
        roots.parent_index = -1;
        roots.depth = 0;
        devinfo_foreach_device_child(root, visit_node, &roots);
    }

    devinfo_free(); /* 快照在此失效：owned 数据必须已在回调中克隆 */
    return st.result;
}
