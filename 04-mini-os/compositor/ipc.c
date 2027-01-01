// Pipa dengan os-init: stdin membawa permintaan (mungkin disertai fd buffer app),
// stdout membawa jawaban satu byte. Catatan program dialihkan ke stderr.
#include <poll.h>
#include <sys/socket.h>
#include <unistd.h>
#include "common.h"

static int reply_fd = -1;

int ipc_open(void) {
    reply_fd = dup(1);
    dup2(2, 1);
    return reply_fd >= 0;
}

int ipc_reply(char code) { return write(reply_fd, &code, 1) == 1; }

int ipc_pending(void) {
    struct pollfd more = {0, POLLIN, 0};
    return poll(&more, 1, 0) > 0;
}

static int read_all(void *p, size_t n) {
    for (char *c = p; n;) {
        ssize_t got = read(0, c, n);
        if (got <= 0) return 0;
        c += got;
        n -= got;
    }
    return 1;
}

int ipc_read(request *r) {
    static uint32_t cap, ints_cap;
    uint32_t head[2];
    char control[CMSG_SPACE(sizeof(int) * MAX_APP_FDS)];
    struct iovec iov = {head, 8};
    struct msghdr m = {0};
    m.msg_iov = &iov;
    m.msg_iovlen = 1;
    m.msg_control = control;
    m.msg_controllen = sizeof control;
    r->app_fd = -1;
    r->app_num_fds = 0;
    r->app_num_ints = 0;
    for (int i = 0; i < MAX_APP_FDS; i++) r->app_fds[i] = -1;
    if (recvmsg(0, &m, MSG_WAITALL) != 8) return 0;
    struct cmsghdr *c = CMSG_FIRSTHDR(&m);
    if (c && c->cmsg_level == SOL_SOCKET && c->cmsg_type == SCM_RIGHTS) {
        int got = (int)((c->cmsg_len - CMSG_LEN(0)) / sizeof(int));
        if (got > MAX_APP_FDS) got = MAX_APP_FDS;
        if (got > 0) {
            memcpy(r->app_fds, CMSG_DATA(c), (size_t)got * sizeof(int));
            r->app_num_fds = got;
            r->app_fd = r->app_fds[0];
        }
    }
    r->size = head[0];
    r->flags = head[1];
    if (r->flags & REQ_APP) {
        if (r->app_fd < 0 || !read_all(&r->app, sizeof r->app)) die("bidang app rusak", r->app_fd);
        if (r->flags & REQ_APP_HANDLE) {
            uint32_t hmeta[2];
            if (!read_all(hmeta, 8)) die("handle app rusak", r->app_num_fds);
            uint32_t n_ints = hmeta[1];
            if (n_ints > 256) die("handle ints terlalu besar", n_ints);
            if (n_ints > ints_cap) {
                r->app_ints = realloc(r->app_ints, (size_t)n_ints * sizeof(int32_t));
                if (!r->app_ints) die("memori handle ints", n_ints);
                ints_cap = n_ints;
            }
            if (n_ints > 0 && !read_all(r->app_ints, (size_t)n_ints * sizeof(int32_t))) die("handle ints rusak", n_ints);
            r->app_num_ints = n_ints;
            // Pilih fd data utama (biasanya fd[1] di MTK, fd[0] di QCOM) untuk fallback display_hwc/display_mdp.
            for (int i = 0; i < r->app_num_fds; i++) {
                off_t sz = lseek(r->app_fds[i], 0, SEEK_END);
                if (sz >= (off_t)r->app.stride * (off_t)r->app.src[3]) {
                    r->app_fd = r->app_fds[i];
                    break;
                }
            }
        }
    }
    if (r->size > 64u << 20) die("frame terlalu besar", r->size);
    if (r->size > cap) {
        r->list = realloc(r->list, cap = r->size);
        if (!r->list) die("memori", r->size);
    }
    return read_all(r->list, r->size);
}
