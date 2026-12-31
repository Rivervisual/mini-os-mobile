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
    static uint32_t cap;
    uint32_t head[2];
    char control[CMSG_SPACE(sizeof(int))];
    struct iovec iov = {head, 8};
    struct msghdr m = {0};
    m.msg_iov = &iov;
    m.msg_iovlen = 1;
    m.msg_control = control;
    m.msg_controllen = sizeof control;
    r->app_fd = -1;
    if (recvmsg(0, &m, MSG_WAITALL) != 8) return 0;
    struct cmsghdr *c = CMSG_FIRSTHDR(&m);
    if (c && c->cmsg_type == SCM_RIGHTS) memcpy(&r->app_fd, CMSG_DATA(c), sizeof(int));
    r->size = head[0];
    r->flags = head[1];
    if (r->flags & REQ_APP && (r->app_fd < 0 || !read_all(&r->app, sizeof r->app))) die("bidang app rusak", r->app_fd);
    if (r->size > 64u << 20) die("frame terlalu besar", r->size);
    if (r->size > cap) {
        r->list = realloc(r->list, cap = r->size);
        if (!r->list) die("memori", r->size);
    }
    return read_all(r->list, r->size);
}
