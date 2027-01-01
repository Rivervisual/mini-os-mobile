// Bagian bersama compositor MINI OS.
#pragma once
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "protocol.h"

static inline void die(const char *stage, long code) {
    printf("GAGAL: %s (0x%lx)\n", stage, code);
    exit(1);
}
// Nilai dari profil perangkat (diteruskan os-init lewat environment).
static inline const char *setting(const char *name, const char *fallback) {
    const char *v = getenv(name);
    return v && *v ? v : fallback;
}

// Ukuran panel (fisik) dan ukuran kanvas UI (logis).
typedef struct {
    int panel_w, panel_h, w, h;
} screen;

// gpu.c
#define BUFFERS 3
typedef struct {
    uint32_t fbo[BUFFERS];
    int fd[BUFFERS];
    uint32_t stride; // piksel
} targets;
void gpu_open(targets *t, int w, int h);
void gpu_finish(void);
void gpu_flush(void);
int gpu_is_no_ahb(void);
void gpu_readback_slot(int slot, int w, int h);
int gpu_has_native_fence(void);
// Mengembalikan sync fd (milik pemanggil) bila EGL_ANDROID_native_fence_sync tersedia, selain itu -1.
int gpu_native_fence_create(void);
// Sinkronisasi slot FBO (3 frame ke belakang -> biasanya sudah selesai 0 ms).
void *gpu_slot_fence_create(void);
void gpu_slot_fence_wait(void *sync);
void gpu_handles(void **egl_dpy, void **egl_lib, void **gl_lib, void **nw_lib);
// Native handle (native_handle_t*) dari slot FBO AHardwareBuffer (NULL bila no_ahb_mode).
const void *gpu_slot_handle(int slot);
// Bila /mnt/shot ada: simpan frame yang baru digambar ke /mnt/screen.raw (RGBA) untuk diagnosis.
void gpu_screenshot(int w, int h);

// scene.c
void scene_open(screen s);
// Kerja sejak panggilan terakhir: tekstur baru, byte tekstur, lapisan digambar ulang.
void scene_stats(int *textures, long *bytes, int *layers);
// Rincian waktu (µs) sejak panggilan terakhir: unggah tekstur, bangun ulang lapisan, gambar utama.
void scene_timings(long *tex_us, long *layer_us, long *draw_us);
// target 0: hanya terapkan tekstur dan lapisan, tanpa menggambar layar.
void scene_draw(const uint8_t *list, size_t len, uint32_t target);

// display_mdp.c
typedef struct {
    uint32_t offset, stride, rgba;
    uint32_t src[4], dst[4]; // x, y, w, h
} app_plane;
void display_open(screen s, int fd[BUFFERS], uint32_t stride);
int display_present(int buffer); // tidak menunggu; 1 bila frame sebelumnya ditolak
int display_present_fence(int buffer, int acquire_fence); // acquire_fence diambil alih (-1 = tanpa fence)
int display_wait(void);
// wait 0: tidak menunggu panel; app_fd diambil alih (ditutup sesudah dipasang).
int display_present_app(int buffer, const app_plane *app, int app_fd, int wait);
int display_present_app_fence(int buffer, const app_plane *app, int app_fd, int app_fence, int ui_fence, int wait);
int display_hwc2_has_app_layer(void);
int display_present_hwc2_app(int buffer, const app_plane *app, const int *fds, int num_fds, const int32_t *ints, uint32_t num_ints);
int display_release(void);

// ipc.c
#define MAX_APP_FDS 8
typedef struct {
    uint32_t size, flags;
    int app_fd;
    int app_fds[MAX_APP_FDS];
    int app_num_fds;
    uint32_t app_num_ints;
    int32_t *app_ints;
    app_plane app;
    uint8_t *list;
} request;
int ipc_open(void);
int ipc_read(request *r);
int ipc_reply(char code);
int ipc_pending(void);

// anim.c
int anim_play(const request *r, const targets *t, int *next, int *last); // 0: os-init pergi
