// Panel MDSS (Qualcomm MDP5): buffer dipasang ke pipe lewat MSMFB_ATOMIC_COMMIT, tanpa salinan.
// Offset struct dihitung dari msm_mdp_ext.h (kernel 4.19).
#include <fcntl.h>
#include <pthread.h>
#include <sys/ioctl.h>
#include <unistd.h>
#include "common.h"

#define ATOMIC_COMMIT 0xC0085380u
#define FORMAT_RGBA 13
#define FORMAT_BGRA 14

static screen scr;
static int panel = -1, ui_pipe, app_pipe, *fds;
static uint32_t stride;

static void put(uint8_t *b, int off, uint32_t v) { memcpy(b + off, &v, 4); }

// Kotak sumber (x, y, w, h) dalam buffer, kotak tujuan dalam koordinat kanvas.
static void plane(uint8_t *l, uint32_t pipe, uint8_t z, uint32_t fmt, int fd, uint32_t offset, uint32_t pitch,
                  const uint32_t src[4], const uint32_t dst[4], int acquire_fence) {
    put(l, 4, pipe);
    l[10] = 0xFF;
    l[12] = z;
    put(l, 16, 0xFFFFFFFF);
    put(l, 24, 1); // opaque
    for (int i = 0; i < 4; i++) {
        int across = !(i & 1); // x dan w ikut lebar, y dan h ikut tinggi
        put(l, 32 + 4 * i, src[i]);
        put(l, 48 + 4 * i, dst[i] * (across ? scr.panel_w : scr.panel_h) / (across ? scr.w : scr.h));
    }
    put(l, 72, pitch / 4); // kernel menghitung pitch dari lebar ini
    put(l, 76, src[1] + src[3]);
    put(l, 80, fmt);
    put(l, 84, (uint32_t)fd);
    put(l, 88, offset);
    put(l, 92, pitch);
    put(l, 132, 1);
    put(l, 136, 1);
    put(l, 140, 1);
    put(l, 144, acquire_fence >= 0 ? (uint32_t)acquire_fence : 0xFFFFFFFFu);
}

static int commit(const uint8_t *layers, uint32_t count) {
    uint8_t c[112] = {0};
    put(c, 0, 0x00010000);
    put(c, 8, 0x02); // tunggu selesai
    put(c, 12, 0xFFFFFFFF);
    put(c, 72, 0xFFFFFFFF);
    uint64_t ptr = count ? (uint64_t)(uintptr_t)layers : 0;
    memcpy(c + 48, &ptr, 8);
    put(c, 56, count);
    if (ioctl(panel, (int)ATOMIC_COMMIT, c) < 0) return 1;
    for (int off = 12; off <= 72; off += 60) {
        int fence;
        memcpy(&fence, c + off, 4);
        if (fence >= 0) close(fence);
    }
    return 0;
}

static void ui_plane(uint8_t *l, int buffer, uint8_t z, int acquire_fence) {
    const uint32_t all[4] = {0, 0, scr.w, scr.h};
    plane(l, ui_pipe, z, FORMAT_RGBA, fds[buffer], 0, stride * 4, all, all, acquire_fence);
}

static int show(int buffer, int acquire_fence) {
    uint8_t l[192] = {0};
    ui_plane(l, buffer, 0, acquire_fence);
    return commit(l, 1);
}

// Frame UI dipasang oleh thread sendiri, supaya GPU bisa menggambar frame berikutnya
// selagi menunggu refresh. Paling banyak satu pemasangan yang tertunda.
static struct {
    pthread_mutex_t lock;
    pthread_cond_t changed;
    int buffer, busy, failed;
    int ui_fence;
    int app_fd; // -1: hanya UI
    int app_fence;
    app_plane app;
} flip = {PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, 0, 0, 0, -1, -1, -1, {0}};

// App di bawah, UI di atas dengan alpha premultiplied: panel yang mencampur.
static int show_app(int buffer, const app_plane *a, int app_fd, int app_fence, int ui_fence) {
    uint8_t l[384] = {0};
    plane(l, app_pipe, 0, a->rgba ? FORMAT_RGBA : FORMAT_BGRA, app_fd, a->offset, a->stride, a->src, a->dst, app_fence);
    ui_plane(l + 192, buffer, 1, ui_fence);
    put(l + 192, 24, 2); // BLEND_OP_PREMULTIPLIED
    return commit(l, 2);
}

static void *flipper(void *unused) {
    pthread_mutex_lock(&flip.lock);
    for (;;) {
        while (!flip.busy) pthread_cond_wait(&flip.changed, &flip.lock);
        int buf = flip.buffer;
        int uf = flip.ui_fence;
        int afd = flip.app_fd;
        int af = flip.app_fence;
        app_plane a = flip.app;
        flip.ui_fence = -1;
        flip.app_fd = -1;
        flip.app_fence = -1;
        pthread_mutex_unlock(&flip.lock);
        int bad;
        if (afd < 0) {
            bad = show(buf, uf);
            if (uf >= 0) close(uf);
        } else {
            bad = show_app(buf, &a, afd, af, uf);
            if (uf >= 0) close(uf);
            if (af >= 0) close(af);
            close(afd); // kernel sudah memegang buffernya
        }
        pthread_mutex_lock(&flip.lock);
        flip.failed |= bad;
        flip.busy = 0;
        pthread_cond_broadcast(&flip.changed);
    }
    return unused;
}

int display_wait(void) {
    pthread_mutex_lock(&flip.lock);
    while (flip.busy) pthread_cond_wait(&flip.changed, &flip.lock);
    int failed = flip.failed;
    flip.failed = 0;
    pthread_mutex_unlock(&flip.lock);
    return failed;
}

static void submit(int buffer, int ui_fence, const app_plane *a, int app_fd, int app_fence) {
    pthread_mutex_lock(&flip.lock);
    if (flip.ui_fence >= 0) close(flip.ui_fence);
    if (flip.app_fence >= 0) close(flip.app_fence);
    flip.buffer = buffer;
    flip.ui_fence = ui_fence;
    flip.app_fd = app_fd;
    flip.app_fence = app_fence;
    if (a) flip.app = *a;
    flip.busy = 1;
    pthread_cond_broadcast(&flip.changed);
    pthread_mutex_unlock(&flip.lock);
}

int display_present(int buffer) {
    return display_present_fence(buffer, -1);
}

int display_present_fence(int buffer, int acquire_fence) {
    int failed = display_wait();
    submit(buffer, acquire_fence, 0, -1, -1);
    return failed;
}

// Buffer app baru dipasang sinkron, supaya os-init baru melepas yang lama sesudah
// panel berpindah. Buffer yang sama boleh dipasang sambil GPU menggambar frame berikutnya.
int display_present_app(int buffer, const app_plane *a, int app_fd, int wait) {
    return display_present_app_fence(buffer, a, app_fd, -1, -1, wait);
}

int display_present_app_fence(int buffer, const app_plane *a, int app_fd, int app_fence, int ui_fence, int wait) {
    int failed = display_wait();
    if (!wait) {
        submit(buffer, ui_fence, a, app_fd, app_fence);
        return failed;
    }
    failed |= show_app(buffer, a, app_fd, app_fence, ui_fence);
    if (ui_fence >= 0) close(ui_fence);
    if (app_fence >= 0) close(app_fence);
    close(app_fd);
    return failed;
}

int display_release(void) {
    int failed = display_wait();
    return commit(0, 0) | failed;
}

void display_open(screen s, int fd[BUFFERS], uint32_t stride_px) {
    scr = s;
    fds = fd;
    stride = stride_px;
    ui_pipe = atoi(setting("GFX_UI_PIPE", "16"));
    app_pipe = atoi(setting("GFX_APP_PIPE", "1"));
    panel = open("/dev/fb0", O_RDWR);
    if (panel < 0) die("buka /dev/fb0", panel);
    pthread_t thread;
    if (pthread_create(&thread, 0, flipper, 0)) die("thread panel", 0);
}
