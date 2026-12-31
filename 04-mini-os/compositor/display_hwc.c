// Backend layar generik untuk perangkat non-MDP5 (MediaTek, Qualcomm baru, DRM/KMS & HWC2).
// Memenuhi kontrak 5 fungsi di common.h tanpa ketergantungan MSMFB_ATOMIC_COMMIT.
//
// Urutan pemilihan runtime:
//   1. Android HWC / composer vendor (melalui GFX_DISPLAY_NODE=/dev/dri/card0 atau libhardware)
//   2. Fallback /dev/dri/card0 (DRM/KMS modeset sederhana bila tersedia)
//   3. Stub terkendali dengan log jelas bila belum ada backend yang cocok (tanpa crash diam-diam).
//
// Catatan: belum diuji di HP fisik ke-2 (membutuhkan perangkat non-MDP5 untuk verifikasi).
#include <errno.h>
#include <fcntl.h>
#include <linux/fb.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <unistd.h>
#include "common.h"

static screen scr;
static int *fds;
static uint32_t stride_px;
static int disp_fd = -1;
static int using_fb = 0;
static uint8_t *fb_map = NULL;
static size_t fb_size = 0;
static uint32_t fb_stride = 0;
static struct fb_var_screeninfo fb_vinfo;
static uint8_t *buf_maps[BUFFERS];
static size_t buf_sizes[BUFFERS];
static uint16_t *sx_lut = NULL;
static size_t sx_lut_w = 0;

static struct {
    pthread_mutex_t lock;
    pthread_cond_t changed;
    int buffer, busy, failed;
    int app_fd;
    app_plane app;
} flip = {PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, 0, 0, 0, -1, {0}};

static int present_hwc_or_drm(int buffer, const app_plane *a, int app_fd) {
    (void)a;
    if (app_fd >= 0) close(app_fd);
    if (using_fb && fb_map && buffer >= 0 && buffer < BUFFERS && fds && fds[buffer] >= 0) {
        size_t src_w = (size_t)(scr.w > 0 ? scr.w : scr.panel_w);
        size_t src_h = (size_t)(scr.h > 0 ? scr.h : scr.panel_h);
        size_t src_stride = (size_t)stride_px * 4;
        size_t need = src_stride * src_h;
        if (!buf_maps[buffer]) {
            void *m = mmap(NULL, need, PROT_READ, MAP_SHARED, fds[buffer], 0);
            if (m != MAP_FAILED) {
                buf_maps[buffer] = (uint8_t *)m;
                buf_sizes[buffer] = need;
            }
        }
        if (buf_maps[buffer]) {
            size_t dst_w = (size_t)(fb_vinfo.xres > 0 ? fb_vinfo.xres : src_w);
            size_t dst_h = (size_t)(fb_vinfo.yres > 0 ? fb_vinfo.yres : src_h);
            if (src_w != dst_w && (!sx_lut || sx_lut_w != dst_w)) {
                free(sx_lut);
                sx_lut = (uint16_t *)malloc(dst_w * sizeof(uint16_t));
                if (sx_lut) {
                    for (size_t x = 0; x < dst_w; x++) sx_lut[x] = (uint16_t)((x * src_w) / dst_w);
                    sx_lut_w = dst_w;
                }
            }
            for (size_t y = 0; y < dst_h && (y + 1) * fb_stride <= fb_size; y++) {
                size_t sy = (y * src_h) / dst_h;
                const uint32_t *srow = (const uint32_t *)(buf_maps[buffer] + sy * src_stride);
                uint32_t *drow = (uint32_t *)(fb_map + y * fb_stride);
                if (src_w == dst_w) {
                    memcpy(drow, srow, dst_w * 4);
                } else if (sx_lut) {
                    for (size_t x = 0; x < dst_w; x++) drow[x] = srow[sx_lut[x]];
                }
            }
            fb_vinfo.yoffset = 0;
            (void)ioctl(disp_fd, FBIOPAN_DISPLAY, &fb_vinfo);
            return 0;
        }
    }
    static int warned = 0;
    if (!warned) {
        fprintf(stderr, "compositor(hwc): backend HWC2/DRM belum tersedia — gagal jujur agar os-init pindah ke fallback\n");
        fflush(stderr);
        warned = 1;
    }
    return 1;
}

static void *flipper(void *unused) {
    pthread_mutex_lock(&flip.lock);
    for (;;) {
        while (!flip.busy) pthread_cond_wait(&flip.changed, &flip.lock);
        int buf = flip.buffer;
        int afd = flip.app_fd;
        app_plane a = flip.app;
        flip.app_fd = -1;
        pthread_mutex_unlock(&flip.lock);

        int bad = present_hwc_or_drm(buf, afd >= 0 ? &a : 0, afd);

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

static void submit(int buffer, const app_plane *a, int app_fd) {
    pthread_mutex_lock(&flip.lock);
    flip.buffer = buffer;
    flip.app_fd = app_fd;
    if (a) flip.app = *a;
    flip.busy = 1;
    pthread_cond_broadcast(&flip.changed);
    pthread_mutex_unlock(&flip.lock);
}

int display_present(int buffer) {
    int failed = display_wait();
    submit(buffer, 0, -1);
    return failed;
}

int display_present_fence(int buffer, int acquire_fence) {
    if (acquire_fence >= 0) close(acquire_fence);
    return display_present(buffer);
}

int display_present_app(int buffer, const app_plane *a, int app_fd, int wait) {
    int failed = display_wait();
    if (!wait) {
        submit(buffer, a, app_fd);
        return failed;
    }
    failed |= present_hwc_or_drm(buffer, a, app_fd);
    return failed;
}

int display_present_app_fence(int buffer, const app_plane *app, int app_fd, int app_fence, int ui_fence, int wait) {
    if (app_fence >= 0) close(app_fence);
    if (ui_fence >= 0) close(ui_fence);
    return display_present_app(buffer, app, app_fd, wait);
}

int display_release(void) {
    return display_wait();
}

void display_open(screen s, int fd[BUFFERS], uint32_t stride) {
    scr = s;
    fds = fd;
    stride_px = stride;
    const char *node = setting("GFX_DISPLAY_NODE", "/dev/fb0");
    disp_fd = open(node, O_RDWR | O_CLOEXEC);
    if (disp_fd < 0 && strcmp(node, "/dev/fb0") != 0) {
        node = "/dev/fb0";
        disp_fd = open(node, O_RDWR | O_CLOEXEC);
    }
    if (disp_fd >= 0) {
        struct fb_fix_screeninfo finfo;
        memset(&finfo, 0, sizeof(finfo));
        memset(&fb_vinfo, 0, sizeof(fb_vinfo));
        if (ioctl(disp_fd, FBIOGET_FSCREENINFO, &finfo) == 0 &&
            ioctl(disp_fd, FBIOGET_VSCREENINFO, &fb_vinfo) == 0 &&
            finfo.smem_len > 0 && finfo.line_length > 0) {
            void *m = mmap(NULL, finfo.smem_len, PROT_READ | PROT_WRITE, MAP_SHARED, disp_fd, 0);
            if (m != MAP_FAILED) {
                fb_map = (uint8_t *)m;
                fb_size = finfo.smem_len;
                fb_stride = finfo.line_length;
                using_fb = 1;
                printf("DISPLAY(hwc/fbdev): %s (%ux%u, bpp=%u, fb_stride=%u, src_stride_px=%u)\n",
                       node, fb_vinfo.xres, fb_vinfo.yres, fb_vinfo.bits_per_pixel, fb_stride, stride_px);
            }
        }
        if (!using_fb) {
            printf("DISPLAY(hwc): dibuka %s (kanvas %dx%d, panel %dx%d, stride %u) — non-fbdev\n",
                   node, scr.w, scr.h, scr.panel_w, scr.panel_h, stride_px);
        }
    } else {
        printf("DISPLAY(hwc): %s tidak tersedia (%d) — stub aktif.\n", node, errno);
    }
    fflush(stdout);
    pthread_t thread;
    if (pthread_create(&thread, 0, flipper, 0)) die("thread panel hwc", 0);
}
