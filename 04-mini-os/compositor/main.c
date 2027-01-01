// Compositor MINI OS: menggambar daftar dari os-ui di GPU dan memasangnya ke panel.
#include <fcntl.h>
#include <linux/fb.h>
#include <poll.h>
#include <sched.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>
#include "common.h"
#include "gl.h"
#include "fsr_pass.h"
#include "app_gpu.h"
#include "bench3d.h"

extern void display_wait_slot_fence(int buffer) __attribute__((weak));
extern int display_vsync_fd(void) __attribute__((weak));
extern void scene_diag(int *ncmd, int *ndraw, int *nblur, int *nfbo);
extern void scene_op_diag(int *nbox, int *nmask, int *nshadow, int *nquad);

static void ui_wait_vsync(void) {
    static long last_us = 0;
    int vfd = display_vsync_fd ? display_vsync_fd() : -1;
    if (vfd >= 0) {
        struct pollfd p = { .fd = vfd, .events = POLLIN };
        if (poll(&p, 1, 20) > 0 && (p.revents & POLLIN)) {
            uint64_t val = 0;
            ssize_t n = read(vfd, &val, sizeof(val));
            (void)n;
        }
    }
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    long now = t.tv_sec * 1000000L + t.tv_nsec / 1000;
    if (last_us > 0 && now - last_us < 14000) {
        usleep((useconds_t)(16667 - (now - last_us)));
        clock_gettime(CLOCK_MONOTONIC, &t);
        now = t.tv_sec * 1000000L + t.tv_nsec / 1000;
    }
    last_us = now;
}

static long now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

// Ukuran panel dibaca dari driver (`fb0` bila ada, selain itu DRM / GFX_PANEL);
// kanvas UI dari os-init (bawaan: sama).
static screen read_screen(void) {
    int pw = 0, ph = 0;
    struct fb_var_screeninfo v = {0};
    const char *disp_node = setting("GFX_DISPLAY_NODE", "/dev/fb0");
    int fb = open(disp_node, O_RDWR);
    if (fb >= 0 && ioctl(fb, FBIOGET_VSCREENINFO, &v) == 0 && v.xres > 0 && v.yres > 0) {
        pw = (int)v.xres;
        ph = (int)v.yres;
    }
    if (fb >= 0) close(fb);
    if (pw <= 0 || ph <= 0) {
        sscanf(setting("GFX_PANEL", ""), "%dx%d", &pw, &ph);
    }
    if (pw <= 0 || ph <= 0) {
        FILE *f = fopen("/sys/class/graphics/fb0/modes", "r");
        if (f) {
            char line[128] = {0};
            if (fgets(line, sizeof(line), f)) {
                const char *c = strchr(line, ':');
                sscanf(c ? c + 1 : line, "%dx%d", &pw, &ph);
            }
            fclose(f);
        }
    }
    if (pw <= 0 || ph <= 0) die("ukuran panel", -1);
    screen s = {pw, ph, pw, ph};
    sscanf(setting("GFX_CANVAS", ""), "%dx%d", &s.w, &s.h);
    return s;
}

// Catatan berkala supaya kecepatan bisa diperiksa dari log.
static void record(long draw, long total) {
    static long sum, worst, count, all, draw_sum;
    sum += total;
    draw_sum += draw;
    if (total > worst) worst = total;
    all++;
    if (++count == 120) {
        printf("GPU: %ld frame, 120 terakhir rata-rata %ld us (gambar %ld us), terburuk %ld us\n", all, sum / count,
               draw_sum / count, worst);
        fflush(stdout);
        sum = worst = count = draw_sum = 0;
    }
}

// Didahulukan dari app, supaya app yang sibuk tidak membuat frame hilang. Dipanggil sesudah GPU
// dibuka (thread driver tetap biasa) dan sebelum thread panel dibuat (ikut naik).
static void run_ahead_of_apps(void) {
    struct sched_param p = {.sched_priority = atoi(setting("GFX_PRIO", "0"))};
    if (p.sched_priority > 0 && sched_setscheduler(0, SCHED_FIFO, &p)) {
        printf("PRIORITAS: ditolak kernel\n");
        fflush(stdout);
    }
}

int main(int argc, char **argv) {
    int bench_only = (argc > 1 && strcmp(argv[1], "--bench3d") == 0);
    if (!bench_only && !ipc_open()) return 1;
    screen scr = read_screen();
    targets t;
    gpu_open(&t, scr.panel_w, scr.panel_h);
    {
        void *gdpy, *gegl, *ggl, *gnw;
        gpu_handles(&gdpy, &gegl, &ggl, &gnw);
        if (!gpu_is_no_ahb()) {
            fsr_pass_open(gdpy, gegl, ggl, gnw, scr.panel_w, scr.panel_h);
            if (strcmp(setting("DISPLAY_BACKEND", "mdp"), "hwc") == 0 ||
                strcmp(setting("GFX_APP_GPU", "0"), "1") == 0) {
                app_gpu_open(gdpy, gegl, ggl, gnw, scr.panel_w, scr.panel_h, scr.w, scr.h);
            }
        }
    }
    scene_open(scr);
    run_ahead_of_apps();
    display_open(scr, t.fd, t.stride);
    if (bench_only) {
        int next = 0;
        return bench3d_run(&scr, &t, &next);
    }
    if (!ipc_reply(REPLY_READY) || !ipc_reply(GFX_VERSION)) return 1;
    printf("PENGGAMBAR: GPU siap, kanvas %dx%d, panel %dx%d\n", scr.w, scr.h, scr.panel_w, scr.panel_h);
    fflush(stdout);

    request r = {0};
    int next = 0, last = 0;
    void *slot_sync[BUFFERS] = {0};
    int has_nf = gpu_has_native_fence();
    uint8_t *prev_ui_buf = NULL;
    size_t prev_ui_sz = 0, prev_ui_cap = 0;
    int prev_hwc2_app = 0;
    long skip_n = 0;
    while (ipc_read(&r)) {
        if (access("/run/gpu-bench3d.trigger", F_OK) == 0) {
            unlink("/run/gpu-bench3d.trigger");
            bench3d_run(&scr, &t, &next);
            if (!ipc_reply(REPLY_SHOWN)) break;
            continue;
        }
        char ack = REPLY_SHOWN;
        if (r.flags & REQ_SEQUENCE) {
            if (!anim_play(&r, &t, &next, &last)) break;
            continue;
        }
        long start = now_us(), drawn = start;
        long t_scene = 0, t_app = 0, t_fin = 0;
        int fresh = r.size > 0;
        int ui_fence = -1;
        int app_composited_gpu = 0;
        int use_hwc2_app = ((r.flags & REQ_APP) && (r.flags & REQ_APP_HANDLE) && display_hwc2_has_app_layer());
        // App-Only Fast Path: saat HWC2 2-layer aktif dan byte UI identik dengan frame committed terakhir,
        // lewati scene_draw + gpu_finish() sepenuhnya (0 ms host GPU!).
        if (fresh && use_hwc2_app && prev_hwc2_app && prev_ui_buf &&
            r.size == prev_ui_sz && memcmp(r.list, prev_ui_buf, r.size) == 0) {
            fresh = 0;
            skip_n++;
        } else if (fresh && use_hwc2_app) {
            if (r.size > prev_ui_cap) {
                uint8_t *nb = (uint8_t *)realloc(prev_ui_buf, r.size);
                if (nb) { prev_ui_buf = nb; prev_ui_cap = r.size; }
            }
            if (prev_ui_buf && prev_ui_cap >= r.size) {
                memcpy(prev_ui_buf, r.list, r.size);
                prev_ui_sz = r.size;
            }
        } else if (fresh) {
            prev_ui_sz = 0;
        }
        prev_hwc2_app = use_hwc2_app;
        if (fresh) {
            if (display_wait_slot_fence) display_wait_slot_fence(next);
            if (slot_sync[next]) {
                gpu_slot_fence_wait(slot_sync[next]);
                slot_sync[next] = 0;
            }
            long ts0 = now_us();
            scene_draw(r.list, r.size, t.fbo[next]);
            t_scene = now_us() - ts0;
            // Bila HWC2 2-layer direct overlay aktif, JANGAN komposit Android di GPU (0 ms GPU pass!).
            if (!use_hwc2_app && (r.flags & REQ_APP) && (r.flags & REQ_APP_HANDLE) && app_gpu_ready()) {
                long ta0 = now_us();
                app_composited_gpu = app_gpu_composite(t.fbo[next], &r.app, r.app_fds, r.app_num_fds, r.app_ints, r.app_num_ints);
                t_app = now_us() - ta0;
            }
            long tf0 = now_us();
            if (gpu_is_no_ahb()) {
                gpu_readback_slot(next, scr.panel_w, scr.panel_h);
            } else if (has_nf && access("/mnt/shot", F_OK) != 0) {
                ui_fence = gpu_native_fence_create();
                if (ui_fence >= 0) {
                    slot_sync[next] = gpu_slot_fence_create();
                } else {
                    gpu_finish();
                }
            } else {
                gpu_finish();
            }
            t_fin = now_us() - tf0;
            drawn = now_us();
            gpu_screenshot(scr.panel_w, scr.panel_h);
            last = next;
            next = (next + 1) % BUFFERS;
        }
        if (r.flags & REQ_APP) {
            static int told;
            static int scaled;
            // Jalur utama: HWC2 2-Layer Direct Overlay (0 ms GPU pass untuk Android!).
            if (use_hwc2_app) {
                if (display_present_hwc2_app(last, &r.app, r.app_fds, r.app_num_fds, r.app_ints, r.app_num_ints))
                    ack = REPLY_REJECTED;
                for (int fi = 0; fi < r.app_num_fds; fi++) r.app_fds[fi] = -1;
                r.app_fd = -1;
                if (ui_fence >= 0) { close(ui_fence); ui_fence = -1; }
                if (!told++ || ack == REPLY_REJECTED) {
                    printf("APP: bidang app %ux%u (HWC2-OVL) %s\n", r.app.src[2], r.app.src[3], ack == REPLY_SHOWN ? "tampil" : "ditolak panel");
                    fflush(stdout);
                }
            } else {
            // Bila fresh == 0 (hanya Android update), JANGAN menggambar ke t.fbo[last] yang sedang
            // di-scanout oleh HWC2.1 hardware OVL! Blit t.fbo[last] -> t.fbo[next] (triple buffer),
            // komposit frame Android ke t.fbo[next], lalu 1x gpu_finish() dan swap last=next.
            if (!app_composited_gpu && !fresh && app_gpu_ready() && (r.flags & REQ_APP_HANDLE)) {
                if (slot_sync[next]) {
                    gpu_slot_fence_wait(slot_sync[next]);
                    slot_sync[next] = 0;
                }
                long tb0 = now_us();
                p_glDisable(GL_SCISSOR_TEST);
                p_glBindFramebuffer(GL_READ_FRAMEBUFFER, t.fbo[last]);
                p_glBindFramebuffer(GL_DRAW_FRAMEBUFFER, t.fbo[next]);
                p_glBlitFramebuffer(0, 0, scr.panel_w, scr.panel_h,
                                      0, 0, scr.panel_w, scr.panel_h,
                                      GL_COLOR_BUFFER_BIT, GL_NEAREST);
                app_composited_gpu = app_gpu_composite(t.fbo[next], &r.app, r.app_fds, r.app_num_fds, r.app_ints, r.app_num_ints);
                if (app_composited_gpu) {
                    long tb1 = now_us();
                    gpu_finish();
                    long tb2 = now_us();
                    static long f0_sum_sub = 0, f0_sum_fin = 0, f0_max = 0, f0_n = 0;
                    long f0_tot = tb2 - tb0;
                    f0_sum_sub += (tb1 - tb0);
                    f0_sum_fin += (tb2 - tb1);
                    if (f0_tot > f0_max) f0_max = f0_tot;
                    if (++f0_n == 30) {
                        printf("GPU_F0: 30f avg sub=%ld fin=%ld tot=%ld us (max %ld us)\n",
                               f0_sum_sub / f0_n, f0_sum_fin / f0_n,
                               (f0_sum_sub + f0_sum_fin) / f0_n, f0_max);
                        fflush(stdout);
                        f0_sum_sub = f0_sum_fin = f0_max = f0_n = 0;
                    }
                    last = next;
                    next = (next + 1) % BUFFERS;
                }
            }
            // Jalur 1 pintu GPU (non-MDP5): display_hwc cukup 1x cached memcpy (~2 ms)!
            if (app_composited_gpu) {
                for (int fi = 0; fi < r.app_num_fds; fi++) {
                    if (r.app_fds[fi] >= 0) close(r.app_fds[fi]);
                    r.app_fds[fi] = -1;
                }
                r.app_fd = -1;
                if (display_present_fence(last, ui_fence)) ack = REPLY_REJECTED;
                ui_fence = -1;
                if (!told++ || ack == REPLY_REJECTED) {
                    printf("APP: bidang app %ux%u (GPU) %s\n", r.app.src[2], r.app.src[3], ack == REPLY_SHOWN ? "tampil" : "ditolak panel");
                    fflush(stdout);
                }
            } else {
                // Tutup FD ekstra selain r.app_fd agar tidak pernah leak.
                for (int fi = 0; fi < r.app_num_fds; fi++) {
                    if (r.app_fds[fi] >= 0 && r.app_fds[fi] != r.app_fd) close(r.app_fds[fi]);
                    r.app_fds[fi] = -1;
                }
                int present_fd = r.app_fd;
                app_plane present_app = r.app;
                int fsr_fd = -1;
                int fsr_fence = -1;
                uint32_t fsr_stride = 0, fsr_w = 0, fsr_h = 0;
                if (fsr_pass_run(r.app_fd, r.app.offset, r.app.stride, (int)r.app.rgba,
                                 r.app.src[2], r.app.src[3], (r.flags & REQ_APP_SAME) != 0,
                                 &fsr_fd, &fsr_stride, &fsr_w, &fsr_h, &fsr_fence)) {
                    close(r.app_fd);
                    present_fd = fsr_fd;
                    present_app.offset = 0;
                    present_app.stride = fsr_stride;
                    present_app.rgba = 1;
                    present_app.src[0] = 0;
                    present_app.src[1] = 0;
                    present_app.src[2] = fsr_w;
                    present_app.src[3] = fsr_h;
                }
                uint32_t phys_dst_w = scr.w > 0 ? (uint32_t)((uint64_t)present_app.dst[2] * (uint64_t)scr.panel_w / (uint64_t)scr.w) : present_app.dst[2];
                uint32_t phys_dst_h = scr.h > 0 ? (uint32_t)((uint64_t)present_app.dst[3] * (uint64_t)scr.panel_h / (uint64_t)scr.h) : present_app.dst[3];
                if (phys_dst_w != present_app.src[2] && scaled++ % 20 == 0) {
                    printf("APP: panel mengecilkan %ux%u -> %ux%u\n",
                           present_app.src[2], present_app.src[3], phys_dst_w, phys_dst_h);
                    fflush(stdout);
                }
                if (display_present_app_fence(last, &present_app, present_fd, fsr_fence, ui_fence, !(r.flags & REQ_APP_SAME))) ack = REPLY_REJECTED;
                ui_fence = -1;
                r.app_fd = -1;
                if (!told++ || ack == REPLY_REJECTED) {
                    printf("APP: bidang app %ux%u %s\n", r.app.src[2], r.app.src[3], ack == REPLY_SHOWN ? "tampil" : "ditolak panel");
                    fflush(stdout);
                }
            }
            }
        } else if (fresh) {
            ui_wait_vsync();
            if (display_present_fence(last, ui_fence)) ack = REPLY_REJECTED;
            ui_fence = -1;
        } else if (display_release()) {
            ack = REPLY_REJECTED;
        }
        if (!fresh && use_hwc2_app && skip_n > 0 && (skip_n % 60 == 0)) {
            printf("GPU_SKIP: %ld app-only frames bypassed host GPU (0 us GLES, sz=%u)\n", skip_n, (unsigned)r.size);
            fflush(stdout);
        }
        if (ui_fence >= 0) close(ui_fence);
        if (r.app_fd >= 0) close(r.app_fd); // kernel sudah memegang buffernya
        if (fresh) {
            long total = now_us() - start;
            record(drawn - start, total);
            static long f1_sc, f1_ap, f1_fn, f1_dp, f1_n, f1_app_n;
            f1_sc += t_scene;
            f1_ap += t_app;
            f1_fn += t_fin;
            f1_dp += (total - (drawn - start));
            if (r.flags & REQ_APP) f1_app_n++;
            if (++f1_n == 60) {
                printf("GPU_F1: 60f avg scene=%ld app=%ld fin=%ld disp=%ld us (with_app=%ld/60 skip=%ld sz=%u)\n",
                       f1_sc / f1_n, f1_ap / f1_n, f1_fn / f1_n, f1_dp / f1_n, f1_app_n, skip_n, (unsigned)r.size);
                fflush(stdout);
                f1_sc = f1_ap = f1_fn = f1_dp = f1_n = f1_app_n = 0;
                skip_n = 0;
            }
            int textures, layers, ncmd = 0, ndraw = 0, nblur = 0, nfbo = 0;
            int nbox = 0, nmask = 0, nshadow = 0, nquad = 0;
            long bytes, tex_us, layer_us, draw_us;
            scene_stats(&textures, &bytes, &layers);
            scene_timings(&tex_us, &layer_us, &draw_us);
            scene_diag(&ncmd, &ndraw, &nblur, &nfbo);
            scene_op_diag(&nbox, &nmask, &nshadow, &nquad);
            if (total > 25000) {
                printf("LAMBAT: gambar %ld us (tex %ld, layer %ld, scene %ld), total %ld us, %d tekstur (%ld byte), %d lapisan, app %u sz=%u ncmd=%d ndraw=%d nblur=%d nfbo=%d [box=%d msk=%d shd=%d qud=%d]\n",
                       drawn - start, tex_us, layer_us, draw_us, total, textures, bytes, layers, r.flags & REQ_APP,
                       (unsigned)r.size, ncmd, ndraw, nblur, nfbo, nbox, nmask, nshadow, nquad);
                fflush(stdout);
            }
        }
        if (!ipc_reply(ack)) break;
    }
    display_release();
    return 0;
}
