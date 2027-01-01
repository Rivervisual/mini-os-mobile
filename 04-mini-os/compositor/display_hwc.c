// Backend layar generik untuk perangkat non-MDP5 (MediaTek, Qualcomm baru, Exynos, Unisoc):
//   1. HWC2.1 zero-copy langsung via dlopen("/vendor/lib64/hw/hwcomposer.<soc>.so")
//      (0% CPU memcpy, hardware OVL flip seperti display_mdp.c di Redmi 3S!)
//   2. Fallback aman: triple-buffered /dev/fb0 auto-RGBA/BGRA bila HWC2 tidak tersedia.
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <linux/fb.h>
#include <poll.h>
#include <pthread.h>
#include <stdio.h>
#include <string.h>
#include <sys/eventfd.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>
#if defined(__aarch64__)
#include <arm_neon.h>
#endif
#include "common.h"

static long hwc_now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

// --- Definisi minimal ABI hardware/hardware.h & hardware/hwcomposer2.h (64-bit) ---
struct h2_hw_device_t;
typedef struct h2_hw_module_t {
    uint32_t tag;
    uint16_t module_api_version;
    uint16_t hal_api_version;
    const char *id;
    const char *name;
    const char *author;
    struct {
        int (*open)(const struct h2_hw_module_t *module, const char *id, struct h2_hw_device_t **device);
    } *methods;
    void *dso;
    uint32_t reserved[32 - 7];
} h2_hw_module_t;

typedef struct h2_hw_device_t {
    uint32_t tag;
    uint32_t version;
    h2_hw_module_t *module;
    uint64_t reserved[12];
    int (*close)(struct h2_hw_device_t *device);
} h2_hw_device_t;

typedef void (*h2_fp_t)(void);
typedef struct h2_device_t {
    h2_hw_device_t common;
    void (*getCapabilities)(struct h2_device_t *device, uint32_t *outCount, int32_t *outCaps);
    h2_fp_t (*getFunction)(struct h2_device_t *device, int32_t descriptor);
} h2_device_t;

typedef uint64_t h2_display_t;
typedef uint64_t h2_layer_t;
typedef struct { int32_t left, top, right, bottom; } h2_rect_t;
typedef struct { float left, top, right, bottom; } h2_frect_t;
typedef struct { size_t numRects; const h2_rect_t *rects; } h2_region_t;

enum {
    H2_FN_ACCEPT_DISPLAY_CHANGES = 1,
    H2_FN_CREATE_LAYER = 2,
    H2_FN_DESTROY_LAYER = 4,
    H2_FN_GET_RELEASE_FENCES = 19,
    H2_FN_PRESENT_DISPLAY = 20,
    H2_FN_REGISTER_CALLBACK = 21,
    H2_FN_SET_CLIENT_TARGET = 23,
    H2_FN_SET_COLOR_TRANSFORM = 25,
    H2_FN_SET_LAYER_BLEND_MODE = 27,
    H2_FN_SET_LAYER_BUFFER = 28,
    H2_FN_SET_LAYER_COMPOSITION_TYPE = 30,
    H2_FN_SET_LAYER_DISPLAY_FRAME = 32,
    H2_FN_SET_LAYER_PLANE_ALPHA = 33,
    H2_FN_SET_LAYER_SOURCE_CROP = 35,
    H2_FN_SET_LAYER_VISIBLE_REGION = 38,
    H2_FN_SET_LAYER_Z_ORDER = 39,
    H2_FN_SET_POWER_MODE = 41,
    H2_FN_SET_VSYNC_ENABLED = 42,
    H2_FN_VALIDATE_DISPLAY = 43,
};

typedef int32_t (*pfn_register_cb)(h2_device_t *, int32_t, void *, h2_fp_t);
typedef int32_t (*pfn_create_layer)(h2_device_t *, h2_display_t, h2_layer_t *);
typedef int32_t (*pfn_destroy_layer)(h2_device_t *, h2_display_t, h2_layer_t);
typedef int32_t (*pfn_set_power)(h2_device_t *, h2_display_t, int32_t);
typedef int32_t (*pfn_set_vsync)(h2_device_t *, h2_display_t, int32_t);
typedef int32_t (*pfn_color_xform)(h2_device_t *, h2_display_t, const float *, int32_t);
typedef int32_t (*pfn_get_rel_fences)(h2_device_t *, h2_display_t, uint32_t *, h2_layer_t *, int32_t *);
typedef int32_t (*pfn_set_ct)(h2_device_t *, h2_display_t, const void *, int32_t, int32_t, h2_region_t);
typedef int32_t (*pfn_validate)(h2_device_t *, h2_display_t, uint32_t *, uint32_t *);
typedef int32_t (*pfn_accept)(h2_device_t *, h2_display_t);
typedef int32_t (*pfn_present)(h2_device_t *, h2_display_t, int32_t *);
typedef int32_t (*pfn_layer_buffer)(h2_device_t *, h2_display_t, h2_layer_t, const void *, int32_t);
typedef int32_t (*pfn_layer_comp)(h2_device_t *, h2_display_t, h2_layer_t, int32_t);
typedef int32_t (*pfn_layer_blend)(h2_device_t *, h2_display_t, h2_layer_t, int32_t);
typedef int32_t (*pfn_layer_alpha)(h2_device_t *, h2_display_t, h2_layer_t, float);
typedef int32_t (*pfn_layer_z)(h2_device_t *, h2_display_t, h2_layer_t, uint32_t);
typedef int32_t (*pfn_layer_crop)(h2_device_t *, h2_display_t, h2_layer_t, h2_frect_t);
typedef int32_t (*pfn_layer_frame)(h2_device_t *, h2_display_t, h2_layer_t, h2_rect_t);
typedef int32_t (*pfn_layer_vis)(h2_device_t *, h2_display_t, h2_layer_t, h2_region_t);

typedef struct {
    int version;
    int numFds;
    int numInts;
    int data[];
} h2_nh_t;

static struct {
    int ready;
    int has_app_layer;
    h2_device_t *dev;
    h2_display_t disp;
    h2_layer_t ui_layer;
    h2_layer_t app_layer;
    int got_hotplug;
    volatile int refresh_pending;
    int vsync_efd;
    int64_t vsync_ts_ns;
    int slot_retire_fence[BUFFERS];
    int cur_app_fds[MAX_APP_FDS];
    int cur_app_nfd;
    int prev_app_fds[MAX_APP_FDS];
    int prev_app_nfd;
    pfn_register_cb register_cb;
    pfn_create_layer create_layer;
    pfn_destroy_layer destroy_layer;
    pfn_set_power set_power;
    pfn_set_vsync set_vsync;
    pfn_color_xform color_xform;
    pfn_set_ct set_ct;
    pfn_get_rel_fences get_rel_fences;
    pfn_validate validate;
    pfn_accept accept;
    pfn_present present;
    pfn_layer_buffer layer_buffer;
    pfn_layer_comp layer_comp;
    pfn_layer_blend layer_blend;
    pfn_layer_alpha layer_alpha;
    pfn_layer_z layer_z;
    pfn_layer_crop layer_crop;
    pfn_layer_frame layer_frame;
    pfn_layer_vis layer_vis;
} H = {.vsync_efd = -1, .slot_retire_fence = {-1, -1, -1}};

static int h2_cb_cookie = 1;
static void on_hotplug(void *data, h2_display_t display, int32_t connected) {
    (void)data;
    printf("DISPLAY(hwc2): hotplug disp=%llu connected=%d\n", (unsigned long long)display, connected);
    fflush(stdout);
    if (connected == 1 && !H.got_hotplug) {
        H.disp = display;
        H.got_hotplug = 1;
    }
}
static void on_refresh(void *data, h2_display_t display) {
    (void)data; (void)display;
    __atomic_store_n(&H.refresh_pending, 1, __ATOMIC_RELEASE);
}
static void on_vsync(void *data, h2_display_t display, int64_t ts) {
    (void)data; (void)display;
    __atomic_store_n(&H.vsync_ts_ns, ts, __ATOMIC_RELEASE);
    if (H.vsync_efd >= 0) {
        uint64_t one = 1;
        ssize_t n = write(H.vsync_efd, &one, sizeof(one));
        (void)n;
    }
}

// Async release reaper untuk prev_app_fds[]: menunggu app_release_fence sebelum close()
// agar Android tidak men-glClear() buffer yang masih dibaca OVL DMA.
#define REAP_CAP 16
typedef struct {
    int fds[MAX_APP_FDS];
    int nfd;
    int fence;
} reap_item_t;
static struct {
    pthread_mutex_t lock;
    pthread_cond_t cond;
    reap_item_t q[REAP_CAP];
    int head, tail, count;
    int started;
} REAP = {PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, {{{{0}}, 0, -1}}, 0, 0, 0, 0};

static void *reaper_thread(void *unused) {
    (void)unused;
    for (;;) {
        pthread_mutex_lock(&REAP.lock);
        while (REAP.count == 0) pthread_cond_wait(&REAP.cond, &REAP.lock);
        reap_item_t it = REAP.q[REAP.head];
        REAP.head = (REAP.head + 1) % REAP_CAP;
        REAP.count--;
        pthread_mutex_unlock(&REAP.lock);

        if (it.fence >= 0) {
            struct pollfd p = { .fd = it.fence, .events = POLLIN };
            poll(&p, 1, 200);
            close(it.fence);
        }
        for (int i = 0; i < it.nfd; i++) {
            if (it.fds[i] >= 0) close(it.fds[i]);
        }
    }
    return NULL;
}

static void reap_enqueue(const int *fds, int nfd, int fence) {
    if (nfd <= 0 && fence < 0) return;
    pthread_mutex_lock(&REAP.lock);
    if (REAP.count < REAP_CAP) {
        reap_item_t *it = &REAP.q[REAP.tail];
        it->nfd = nfd;
        it->fence = fence;
        for (int i = 0; i < nfd; i++) it->fds[i] = fds[i];
        REAP.tail = (REAP.tail + 1) % REAP_CAP;
        REAP.count++;
        pthread_cond_signal(&REAP.cond);
        pthread_mutex_unlock(&REAP.lock);
        return;
    }
    pthread_mutex_unlock(&REAP.lock);
    // Queue penuh: fallback aman, tunggu sebentar dan tutup langsung.
    if (fence >= 0) {
        struct pollfd p = { .fd = fence, .events = POLLIN };
        poll(&p, 1, 50);
        close(fence);
    }
    for (int i = 0; i < nfd; i++) if (fds[i] >= 0) close(fds[i]);
}

static int try_open_hwc2(screen s) {
    // Allow opt-out via GFX_NO_HWC2=1 if debugging.
    if (strcmp(setting("GFX_NO_HWC2", "0"), "1") == 0) return 0;

    char path[256] = {0};
    const char *explicit_so = getenv("GFX_HWC_SO");
    if (explicit_so && *explicit_so) {
        snprintf(path, sizeof(path), "%s", explicit_so);
    } else {
        DIR *d = opendir("/vendor/lib64/hw");
        if (!d) return 0;
        struct dirent *de;
        while ((de = readdir(d)) != NULL) {
            if (strncmp(de->d_name, "hwcomposer.", 11) == 0 && strstr(de->d_name, ".so") &&
                !strstr(de->d_name, "waydroid") && !strstr(de->d_name, "default")) {
                snprintf(path, sizeof(path), "/vendor/lib64/hw/%s", de->d_name);
                break;
            }
        }
        closedir(d);
    }
    if (!path[0]) return 0;

    void *lib = dlopen(path, RTLD_NOW);
    if (!lib) {
        printf("DISPLAY(hwc2): dlopen %s gagal: %s\n", path, dlerror());
        fflush(stdout);
        return 0;
    }
    h2_hw_module_t *hmi = (h2_hw_module_t *)dlsym(lib, "HMI");
    if (!hmi || !hmi->methods || !hmi->methods->open) return 0;

    h2_hw_device_t *raw = NULL;
    int rc = hmi->methods->open(hmi, "composer", &raw);
    if (rc != 0 || !raw) {
        printf("DISPLAY(hwc2): open %s gagal rc=%d\n", path, rc);
        fflush(stdout);
        return 0;
    }
    h2_device_t *dev = (h2_device_t *)raw;
    if (!dev->getFunction) return 0;
    H.dev = dev;

#define H2SYM(field, desc, type) H.field = (type)dev->getFunction(dev, desc)
    H2SYM(register_cb, H2_FN_REGISTER_CALLBACK, pfn_register_cb);
    H2SYM(create_layer, H2_FN_CREATE_LAYER, pfn_create_layer);
    H2SYM(destroy_layer, H2_FN_DESTROY_LAYER, pfn_destroy_layer);
    H2SYM(set_power, H2_FN_SET_POWER_MODE, pfn_set_power);
    H2SYM(set_vsync, H2_FN_SET_VSYNC_ENABLED, pfn_set_vsync);
    H2SYM(color_xform, H2_FN_SET_COLOR_TRANSFORM, pfn_color_xform);
    H2SYM(set_ct, H2_FN_SET_CLIENT_TARGET, pfn_set_ct);
    H2SYM(get_rel_fences, H2_FN_GET_RELEASE_FENCES, pfn_get_rel_fences);
    H2SYM(validate, H2_FN_VALIDATE_DISPLAY, pfn_validate);
    H2SYM(accept, H2_FN_ACCEPT_DISPLAY_CHANGES, pfn_accept);
    H2SYM(present, H2_FN_PRESENT_DISPLAY, pfn_present);
    H2SYM(layer_buffer, H2_FN_SET_LAYER_BUFFER, pfn_layer_buffer);
    H2SYM(layer_comp, H2_FN_SET_LAYER_COMPOSITION_TYPE, pfn_layer_comp);
    H2SYM(layer_blend, H2_FN_SET_LAYER_BLEND_MODE, pfn_layer_blend);
    H2SYM(layer_alpha, H2_FN_SET_LAYER_PLANE_ALPHA, pfn_layer_alpha);
    H2SYM(layer_z, H2_FN_SET_LAYER_Z_ORDER, pfn_layer_z);
    H2SYM(layer_crop, H2_FN_SET_LAYER_SOURCE_CROP, pfn_layer_crop);
    H2SYM(layer_frame, H2_FN_SET_LAYER_DISPLAY_FRAME, pfn_layer_frame);
    H2SYM(layer_vis, H2_FN_SET_LAYER_VISIBLE_REGION, pfn_layer_vis);
#undef H2SYM

    if (!H.register_cb || !H.create_layer || !H.validate || !H.accept || !H.present ||
        !H.layer_buffer || !H.layer_comp || !H.layer_crop || !H.layer_frame) {
        printf("DISPLAY(hwc2): fungsi HWC2 tidak lengkap di %s\n", path);
        fflush(stdout);
        return 0;
    }

    H.register_cb(dev, 1 /* HOTPLUG */, &h2_cb_cookie, (h2_fp_t)on_hotplug);
    H.register_cb(dev, 2 /* REFRESH */, &h2_cb_cookie, (h2_fp_t)on_refresh);
    H.register_cb(dev, 3 /* VSYNC */, &h2_cb_cookie, (h2_fp_t)on_vsync);
    for (int i = 0; i < 60 && !H.got_hotplug; i++) usleep(10000);
    if (!H.got_hotplug) {
        printf("DISPLAY(hwc2): hotplug timeout di %s\n", path);
        fflush(stdout);
        return 0;
    }
    if (H.vsync_efd < 0) H.vsync_efd = eventfd(0, EFD_NONBLOCK | EFD_CLOEXEC);
    if (H.set_power) H.set_power(dev, H.disp, 2 /* ON */);
    if (H.set_vsync) H.set_vsync(dev, H.disp, 1 /* HWC2_VSYNC_ENABLE */);
    if (H.color_xform) {
        static const float ident[16] = {1,0,0,0, 0,1,0,0, 0,0,1,0, 0,0,0,1};
        H.color_xform(dev, H.disp, ident, 0 /* IDENTITY */);
    }

    rc = H.create_layer(dev, H.disp, &H.ui_layer);
    if (rc != 0) {
        printf("DISPLAY(hwc2): createLayer ui gagal rc=%d\n", rc);
        fflush(stdout);
        return 0;
    }

    // Layer 0 (Z=0): Android native_handle_t direct overlay (0 ms GPU pass).
    // Layer 1 (Z=1): Mini OS UI (PREMULTIPLIED bila app aktif, OP_HOLE alpha=0).
    H.has_app_layer = 0;
    if (strcmp(setting("GFX_NO_HWC2_APP_LAYER", "0"), "1") != 0) {
        int32_t arc = H.create_layer(dev, H.disp, &H.app_layer);
        if (arc == 0) {
            h2_rect_t zero_f = {0, 0, s.panel_w, s.panel_h};
            h2_frect_t zero_c = {0.f, 0.f, (float)s.panel_w, (float)s.panel_h};
            h2_region_t empty_vis = {0, NULL};
            H.layer_comp(dev, H.disp, H.app_layer, 2 /* DEVICE */);
            if (H.layer_blend) H.layer_blend(dev, H.disp, H.app_layer, 1 /* NONE */);
            if (H.layer_alpha) H.layer_alpha(dev, H.disp, H.app_layer, 0.0f);
            if (H.layer_z) H.layer_z(dev, H.disp, H.app_layer, 0);
            H.layer_crop(dev, H.disp, H.app_layer, zero_c);
            H.layer_frame(dev, H.disp, H.app_layer, zero_f);
            if (H.layer_vis) H.layer_vis(dev, H.disp, H.app_layer, empty_vis);
            H.has_app_layer = 1;
        } else {
            printf("DISPLAY(hwc2): createLayer app gagal rc=%d (fallback GPU composite)\n", arc);
        }
    }

    h2_rect_t frame = {0, 0, s.panel_w, s.panel_h};
    h2_frect_t crop = {0.f, 0.f, (float)s.panel_w, (float)s.panel_h};
    h2_region_t vis = {1, &frame};
    H.layer_comp(dev, H.disp, H.ui_layer, 2 /* DEVICE */);
    if (H.layer_blend) H.layer_blend(dev, H.disp, H.ui_layer, 1 /* NONE */);
    if (H.layer_alpha) H.layer_alpha(dev, H.disp, H.ui_layer, 1.0f);
    if (H.layer_z) H.layer_z(dev, H.disp, H.ui_layer, H.has_app_layer ? 1 : 0);
    H.layer_crop(dev, H.disp, H.ui_layer, crop);
    H.layer_frame(dev, H.disp, H.ui_layer, frame);
    if (H.layer_vis) H.layer_vis(dev, H.disp, H.ui_layer, vis);

    H.ready = 1;
    printf("DISPLAY(hwc2): AKTIF %s (ver=0x%x disp=%llu ui=%llu app=%llu(%d) panel=%dx%d hotplug=%d) — ZERO-COPY!\n",
           path, raw->version, (unsigned long long)H.disp, (unsigned long long)H.ui_layer,
           (unsigned long long)H.app_layer, H.has_app_layer,
           s.panel_w, s.panel_h, H.got_hotplug);
    fflush(stdout);
    return 1;
}

static screen scr;
static int *fds;
static uint32_t stride_px;
static int disp_fd = -1;
static int using_fb = 0;
static uint8_t *fb_map = NULL;
static size_t fb_size = 0;
static uint32_t fb_stride = 0;
static struct fb_var_screeninfo fb_vinfo;
static int fb_is_rgba = 1;
static int fb_pages = 1;
static int fb_page = 0;
static uint8_t *buf_maps[BUFFERS];
static size_t buf_sizes[BUFFERS];

static struct {
    pthread_mutex_t lock;
    pthread_cond_t changed;
    int buffer, busy, failed;
    int app_fd;
    app_plane app;
    int is_hwc2_app;
    int app_fds[MAX_APP_FDS];
    int app_num_fds;
    int32_t *app_ints;
    uint32_t app_num_ints;
    uint32_t app_ints_cap;
} flip = {PTHREAD_MUTEX_INITIALIZER, PTHREAD_COND_INITIALIZER, 0, 0, 0, -1, {0}, 0, {-1,-1,-1,-1,-1,-1,-1,-1}, 0, NULL, 0, 0};

static int present_hwc2(int buffer, const app_plane *a, const int *afds, int anum_fds,
                        const int32_t *aints, uint32_t anum_ints) {
    const void *nh = gpu_slot_handle(buffer);
    if (!nh) return 1;
    static int frame_i = 0;
    int fi = ++frame_i;
    long t0 = hwc_now_us();

    int with_app = (H.has_app_layer && a && afds && anum_fds > 0 && anum_ints > 0);
    h2_nh_t *app_nh = NULL;
    if (with_app) {
        size_t sz = sizeof(h2_nh_t) + ((size_t)anum_fds + (size_t)anum_ints) * sizeof(int);
        app_nh = (h2_nh_t *)malloc(sz);
        if (app_nh) {
            app_nh->version = (int)sizeof(h2_nh_t);
            app_nh->numFds = anum_fds;
            app_nh->numInts = (int)anum_ints;
            for (int i = 0; i < anum_fds; i++) app_nh->data[i] = afds[i];
            for (uint32_t i = 0; i < anum_ints; i++) app_nh->data[anum_fds + (int)i] = aints[i];
        } else {
            with_app = 0;
        }
    }

    if (H.has_app_layer) {
        if (with_app) {
            if (H.app_layer == 0) {
                if (H.create_layer(H.dev, H.disp, &H.app_layer) != 0) {
                    H.app_layer = 0;
                    free(app_nh);
                    for (int i = 0; i < anum_fds; i++) if (afds[i] >= 0) close(afds[i]);
                    return 1;
                }
            }
            int lw = scr.w > 0 ? scr.w : scr.panel_w;
            int lh = scr.h > 0 ? scr.h : scr.panel_h;
            int dx = (int)((int64_t)a->dst[0] * scr.panel_w / lw);
            int dy = (int)((int64_t)a->dst[1] * scr.panel_h / lh);
            int dw = (int)((int64_t)a->dst[2] * scr.panel_w / lw);
            int dh = (int)((int64_t)a->dst[3] * scr.panel_h / lh);
            if (dx < 0) { dw += dx; dx = 0; }
            if (dy < 0) { dh += dy; dy = 0; }
            if (dx + dw > scr.panel_w) dw = scr.panel_w - dx;
            if (dy + dh > scr.panel_h) dh = scr.panel_h - dy;
            h2_rect_t af = {dx, dy, dx + dw, dy + dh};
            h2_frect_t ac = {(float)a->src[0], (float)a->src[1],
                             (float)(a->src[0] + a->src[2]), (float)(a->src[1] + a->src[3])};
            h2_region_t avis = {1, &af};
            H.layer_comp(H.dev, H.disp, H.app_layer, 2 /* DEVICE */);
            if (H.layer_blend) H.layer_blend(H.dev, H.disp, H.app_layer, 1 /* NONE */);
            if (H.layer_alpha) H.layer_alpha(H.dev, H.disp, H.app_layer, 1.0f);
            if (H.layer_z) H.layer_z(H.dev, H.disp, H.app_layer, 0);
            H.layer_crop(H.dev, H.disp, H.app_layer, ac);
            H.layer_frame(H.dev, H.disp, H.app_layer, af);
            if (H.layer_vis) H.layer_vis(H.dev, H.disp, H.app_layer, avis);
            int32_t arc = H.layer_buffer(H.dev, H.disp, H.app_layer, app_nh, -1);
            if (arc != 0) {
                static int wa = 0;
                if (wa++ < 5) { printf("HWC2: setLayerBuffer(app) rc=%d\n", arc); fflush(stdout); }
                free(app_nh);
                for (int i = 0; i < anum_fds; i++) if (afds[i] >= 0) close(afds[i]);
                return 1;
            }
            if (H.layer_blend) H.layer_blend(H.dev, H.disp, H.ui_layer, 2 /* PREMULTIPLIED */);
        } else {
            // Saat app tidak aktif (homescreen), hancurkan app_layer alih-alih SOLID_COLOR
            // agar OVL mt6785 tidak jatuh ke types=1.
            if (H.app_layer != 0 && H.destroy_layer) {
                H.destroy_layer(H.dev, H.disp, H.app_layer);
                H.app_layer = 0;
            }
            if (H.layer_blend) H.layer_blend(H.dev, H.disp, H.ui_layer, 1 /* NONE */);
        }
    }

    int32_t rc = H.layer_buffer(H.dev, H.disp, H.ui_layer, nh, -1);
    if (rc != 0) {
        static int w = 0;
        if (w++ < 5) { printf("HWC2: setLayerBuffer(ui) rc=%d\n", rc); fflush(stdout); }
        free(app_nh);
        if (with_app) for (int i = 0; i < anum_fds; i++) if (afds[i] >= 0) close(afds[i]);
        return 1;
    }
    if (H.set_ct) {
        h2_region_t empty = {0, NULL};
        H.set_ct(H.dev, H.disp, nh, -1, 0, empty);
    }
    uint32_t num_types = 0, num_reqs = 0;
    rc = H.validate(H.dev, H.disp, &num_types, &num_reqs);
    free(app_nh);
    if (rc != 0 && rc != 3 /* HAS_CHANGES */) {
        static int w = 0;
        if (w++ < 5) { printf("HWC2: validateDisplay rc=%d (app=%d)\n", rc, with_app); fflush(stdout); }
        if (with_app) for (int i = 0; i < anum_fds; i++) if (afds[i] >= 0) close(afds[i]);
        return 1;
    }
    if (rc == 3) H.accept(H.dev, H.disp);
    long t1 = hwc_now_us();

    // Wajib drain release fences SEBELUM H.present() agar fdleak detector HWC2 MTK tidak SIGABRT!
    // (poll(slot_retire_fence) dipindah ke sebelum scene_draw di main.c agar validate->present atomik.)
    if (H.get_rel_fences) {
        uint32_t nr0 = 8;
        h2_layer_t l0[8] = {0};
        int32_t f0[8] = {-1, -1, -1, -1, -1, -1, -1, -1};
        H.get_rel_fences(H.dev, H.disp, &nr0, l0, f0);
        for (uint32_t k = 0; k < nr0; k++) if (f0[k] >= 0) close(f0[k]);
    }
    long t_poll = hwc_now_us();
    int32_t retire = -1;
    rc = H.present(H.dev, H.disp, &retire);
    long t2 = hwc_now_us();
    int app_rel_fence = -1;
    int ui_rel_fence = -1;
    if (H.get_rel_fences) {
        uint32_t nrel = 8;
        h2_layer_t ls[8] = {0};
        int32_t fs[8] = {-1, -1, -1, -1, -1, -1, -1, -1};
        H.get_rel_fences(H.dev, H.disp, &nrel, ls, fs);
        for (uint32_t k = 0; k < nrel; k++) {
            if (fs[k] < 0) continue;
            if (with_app && H.app_layer != 0 && ls[k] == H.app_layer && app_rel_fence < 0) {
                app_rel_fence = fs[k];
            } else if (ls[k] == H.ui_layer && ui_rel_fence < 0) {
                ui_rel_fence = fs[k];
            } else {
                close(fs[k]);
            }
        }
    }
    if (buffer >= 0 && buffer < BUFFERS) {
        int next_f = -1;
        if (ui_rel_fence >= 0) {
            next_f = ui_rel_fence;
            if (retire >= 0) close(retire);
        } else {
            next_f = retire;
        }
        int old_f = __atomic_exchange_n(&H.slot_retire_fence[buffer], next_f, __ATOMIC_ACQ_REL);
        if (old_f >= 0) close(old_f);
    } else {
        if (ui_rel_fence >= 0) close(ui_rel_fence);
        if (retire >= 0) close(retire);
    }
    // Async release reaper: jangan close prev_app_fds[] sebelum app_release_fence signaled.
    if (with_app) {
        if (H.prev_app_nfd > 0 || app_rel_fence >= 0) {
            reap_enqueue(H.prev_app_fds, H.prev_app_nfd, app_rel_fence);
            for (int i = 0; i < H.prev_app_nfd; i++) H.prev_app_fds[i] = -1;
            H.prev_app_nfd = 0;
        }
        for (int i = 0; i < H.cur_app_nfd; i++) H.prev_app_fds[i] = H.cur_app_fds[i];
        H.prev_app_nfd = H.cur_app_nfd;
        H.cur_app_nfd = anum_fds;
        for (int i = 0; i < anum_fds; i++) H.cur_app_fds[i] = afds[i];
    } else if (app_rel_fence >= 0) {
        close(app_rel_fence);
    }
    if (rc != 0) {
        static int w = 0;
        if (w++ < 5) { printf("HWC2: presentDisplay rc=%d\n", rc); fflush(stdout); }
        return 1;
    }
    if (fi <= 5 || (t2 - t0) > 12000 || (fi % 60 == 0) || (with_app && fi <= 20)) {
        printf("HWC2: val=%ld poll=%ld pres=%ld tot=%ld us (buf=%d app=%d types=%u retire=%d)\n",
               t1 - t0, t_poll - t1, t2 - t_poll, t2 - t0, buffer, with_app, num_types, retire);
        fflush(stdout);
    }
    return 0;
}

static int present_hwc_or_drm(int buffer, const app_plane *a, int app_fd) {
    if (H.ready && !a && app_fd < 0) {
        return present_hwc2(buffer, NULL, NULL, 0, NULL, 0);
    }
    if (using_fb && fb_map && buffer >= 0 && buffer < BUFFERS && fds && fds[buffer] >= 0) {
        size_t log_w = (size_t)(scr.w > 0 ? scr.w : scr.panel_w);
        size_t log_h = (size_t)(scr.h > 0 ? scr.h : scr.panel_h);
        size_t src_w = (size_t)(scr.panel_w > 0 ? scr.panel_w : log_w);
        size_t src_h = (size_t)(scr.panel_h > 0 ? scr.panel_h : log_h);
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
            size_t copy_w = src_w < dst_w ? src_w : dst_w;

            int has_app = 0;
            size_t px = 0, py = 0, pw = 0, ph = 0;
            size_t app_w = 0, app_h = 0, app_stride = 0, app_need = 0;
            if (a && app_fd >= 0 && a->src[2] > 0 && a->src[3] > 0 && a->dst[2] > 0 && a->dst[3] > 0) {
                app_w = a->src[2];
                app_h = a->src[3];
                app_stride = a->stride;
                app_need = (size_t)a->offset + app_stride * (a->src[1] + app_h);
                if (app_stride >= app_w * 4) {
                    px = ((size_t)a->dst[0] * dst_w) / log_w;
                    py = ((size_t)a->dst[1] * dst_h) / log_h;
                    pw = ((size_t)a->dst[2] * dst_w) / log_w;
                    ph = ((size_t)a->dst[3] * dst_h) / log_h;
                    if (px + pw > dst_w) pw = dst_w > px ? dst_w - px : 0;
                    if (py + ph > dst_h) ph = dst_h > py ? dst_h - py : 0;
                    has_app = (pw > 0 && ph > 0);
                }
            }

            long t0 = hwc_now_us(), t_mmap = t0, t_ui = t0, t_app = t0, t_pan = t0;
            void *am = NULL;
            if (has_app) {
                am = mmap(NULL, app_need, PROT_READ, MAP_SHARED, app_fd, 0);
                if (am == MAP_FAILED) { am = NULL; has_app = 0; }
            }
            t_mmap = hwc_now_us();

            int next_page = (fb_pages > 1) ? ((fb_page + 1) % fb_pages) : 0;
            size_t page_off = (size_t)next_page * dst_h * fb_stride;
            uint8_t *dst_base = (page_off + dst_h * fb_stride <= fb_size) ? (fb_map + page_off) : fb_map;
            size_t dst_limit = fb_size - (size_t)(dst_base - fb_map);

            int full_cover = (has_app && px == 0 && pw == dst_w);
            for (size_t y = 0; y < dst_h && y < src_h && (y + 1) * fb_stride <= dst_limit; y++) {
                if (full_cover && y >= py && y < py + ph) continue;
                const uint32_t *srow = (const uint32_t *)(buf_maps[buffer] + y * src_stride);
                uint32_t *drow = (uint32_t *)(dst_base + y * fb_stride);
                memcpy(drow, srow, copy_w * 4);
            }
            t_ui = hwc_now_us();

            int swap_rb = has_app ? (((int)(a->rgba != 0)) != fb_is_rgba) : 0;
            if (has_app && am) {
                const uint8_t *abuf = (const uint8_t *)am + a->offset;
                static uint32_t *row_buf = NULL;
                static size_t row_cap = 0;
                if (swap_rb && pw > row_cap) {
                    uint32_t *nb = (uint32_t *)realloc(row_buf, pw * sizeof(uint32_t));
                    if (nb) { row_buf = nb; row_cap = pw; }
                }
                for (size_t y = 0; y < ph && (py + y + 1) * fb_stride <= dst_limit; y++) {
                    size_t sy = a->src[1] + (app_h == ph ? y : (y * app_h) / ph);
                    const uint32_t *srow = (const uint32_t *)(abuf + sy * app_stride) + a->src[0];
                    uint32_t *drow = (uint32_t *)(dst_base + (py + y) * fb_stride) + px;
                    if (app_w == pw && !swap_rb) {
                        memcpy(drow, srow, pw * 4);
                    } else if (row_buf && row_cap >= pw) {
                        for (size_t x = 0; x < pw; x++) {
                            size_t sx = (app_w == pw) ? x : (x * app_w) / pw;
                            uint32_t raw = srow[sx];
                            row_buf[x] = swap_rb
                                ? (0xFF000000u | ((raw & 0x000000FFu) << 16) | (raw & 0x0000FF00u) | ((raw >> 16) & 0x000000FFu))
                                : (0xFF000000u | (raw & 0x00FFFFFFu));
                        }
                        memcpy(drow, row_buf, pw * 4);
                    }
                }
                munmap(am, app_need);
            }
            t_app = hwc_now_us();
            if (app_fd >= 0) close(app_fd);
            fb_vinfo.yoffset = (dst_base == fb_map) ? 0u : (uint32_t)(next_page * dst_h);
            if (ioctl(disp_fd, FBIOPAN_DISPLAY, &fb_vinfo) == 0) {
                fb_page = (dst_base == fb_map) ? 0 : next_page;
            }
            t_pan = hwc_now_us();
            if (has_app) {
                static int dbg_n = 0;
                if (dbg_n++ < 5 || (t_pan - t0) > 16667) {
                    printf("HWC_APP: mmap=%ld ui=%ld app=%ld pan=%ld total=%ld us (swap_rb=%d page=%d)\n",
                           t_mmap - t0, t_ui - t_mmap, t_app - t_ui, t_pan - t_app, t_pan - t0, swap_rb, fb_page);
                    fflush(stdout);
                }
            } else if ((t_pan - t0) > 16667) {
                printf("HWC_UI: copy=%ld pan=%ld total=%ld us (page=%d)\n",
                       t_ui - t_mmap, t_pan - t_app, t_pan - t0, fb_page);
                fflush(stdout);
            }
            return 0;
        }
    }
    if (app_fd >= 0) close(app_fd);
    return 1;
}

static void *flipper(void *unused) {
    pthread_mutex_lock(&flip.lock);
    for (;;) {
        while (!flip.busy) pthread_cond_wait(&flip.changed, &flip.lock);
        int buf = flip.buffer;
        int is_h2a = flip.is_hwc2_app;
        int afd = flip.app_fd;
        app_plane a = flip.app;
        int afds[MAX_APP_FDS];
        int anum_fds = flip.app_num_fds;
        for (int i = 0; i < anum_fds; i++) {
            afds[i] = flip.app_fds[i];
            flip.app_fds[i] = -1;
        }
        uint32_t anum_ints = flip.app_num_ints;
        int32_t *aints = NULL;
        if (is_h2a && anum_ints > 0 && flip.app_ints) {
            aints = (int32_t *)malloc((size_t)anum_ints * sizeof(int32_t));
            if (aints) memcpy(aints, flip.app_ints, (size_t)anum_ints * sizeof(int32_t));
        }
        flip.is_hwc2_app = 0;
        flip.app_num_fds = 0;
        flip.app_num_ints = 0;
        flip.app_fd = -1;
        pthread_mutex_unlock(&flip.lock);

        int bad;
        if (is_h2a) {
            // Kepemilikan afds[] berpindah ke H.cur_app_fds / H.prev_app_fds (ditutup setelah app_release_fence selesai).
            bad = present_hwc2(buf, &a, afds, anum_fds, aints, anum_ints);
            free(aints);
        } else {
            bad = present_hwc_or_drm(buf, afd >= 0 ? &a : 0, afd);
        }

        pthread_mutex_lock(&flip.lock);
        flip.failed |= bad;
        flip.busy = 0;
        pthread_cond_broadcast(&flip.changed);
    }
    return unused;
}

int display_hwc2_has_app_layer(void) {
    return H.ready && H.has_app_layer;
}

int display_take_refresh_pending(void) {
    return __atomic_exchange_n(&H.refresh_pending, 0, __ATOMIC_ACQ_REL);
}

int display_vsync_fd(void) {
    return H.vsync_efd;
}

int64_t display_last_vsync_ns(void) {
    return __atomic_load_n(&H.vsync_ts_ns, __ATOMIC_ACQUIRE);
}

void display_wait_slot_fence(int buffer) {
    if (!H.ready || buffer < 0 || buffer >= BUFFERS) return;
    int fd = __atomic_exchange_n(&H.slot_retire_fence[buffer], -1, __ATOMIC_ACQ_REL);
    if (fd >= 0) {
        struct pollfd pfd = { .fd = fd, .events = POLLIN };
        poll(&pfd, 1, 100);
        close(fd);
    }
}

int display_present_hwc2_app(int buffer, const app_plane *a, const int *afds, int anum_fds,
                             const int32_t *aints, uint32_t anum_ints) {
    int failed = display_wait();
    pthread_mutex_lock(&flip.lock);
    flip.buffer = buffer;
    flip.is_hwc2_app = 1;
    flip.app_fd = -1;
    if (a) flip.app = *a;
    if (anum_fds > MAX_APP_FDS) anum_fds = MAX_APP_FDS;
    for (int i = 0; i < anum_fds; i++) flip.app_fds[i] = afds[i];
    flip.app_num_fds = anum_fds;
    if (anum_ints > flip.app_ints_cap) {
        int32_t *nb = (int32_t *)realloc(flip.app_ints, (size_t)anum_ints * sizeof(int32_t));
        if (nb) { flip.app_ints = nb; flip.app_ints_cap = anum_ints; }
    }
    if (flip.app_ints && flip.app_ints_cap >= anum_ints && anum_ints > 0) {
        memcpy(flip.app_ints, aints, (size_t)anum_ints * sizeof(int32_t));
        flip.app_num_ints = anum_ints;
    } else {
        flip.app_num_ints = 0;
    }
    flip.busy = 1;
    pthread_cond_broadcast(&flip.changed);
    pthread_mutex_unlock(&flip.lock);
    return failed;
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
    if (try_open_hwc2(s)) {
        if (!REAP.started) {
            pthread_t rt;
            if (pthread_create(&rt, 0, reaper_thread, 0) == 0) {
                pthread_detach(rt);
                REAP.started = 1;
            }
        }
        pthread_t thread;
        if (pthread_create(&thread, 0, flipper, 0)) die("thread panel hwc2", 0);
        return;
    }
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
                fb_is_rgba = (fb_vinfo.red.offset == 0 && fb_vinfo.blue.offset == 16);
                size_t page_bytes = (size_t)fb_stride * (size_t)fb_vinfo.yres;
                fb_pages = (page_bytes > 0 && finfo.smem_len >= page_bytes)
                    ? (int)(finfo.smem_len / page_bytes) : 1;
                if (fb_pages > 3) fb_pages = 3;
                fb_page = 0;
                using_fb = 1;
                printf("DISPLAY(hwc/fbdev): %s (%ux%u, bpp=%u, fb_stride=%u, src_stride_px=%u, pages=%d, fb_is_rgba=%d, R=%u/%u G=%u/%u B=%u/%u A=%u/%u)\n",
                       node, fb_vinfo.xres, fb_vinfo.yres, fb_vinfo.bits_per_pixel, fb_stride, stride_px,
                       fb_pages, fb_is_rgba,
                       fb_vinfo.red.offset, fb_vinfo.red.length,
                       fb_vinfo.green.offset, fb_vinfo.green.length,
                       fb_vinfo.blue.offset, fb_vinfo.blue.length,
                       fb_vinfo.transp.offset, fb_vinfo.transp.length);
            }
        }
    } else {
        printf("DISPLAY(hwc): %s tidak tersedia (%d) — stub aktif.\n", node, errno);
    }
    fflush(stdout);
    pthread_t thread;
    if (pthread_create(&thread, 0, flipper, 0)) die("thread panel hwc", 0);
}
