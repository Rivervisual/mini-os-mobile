// Compositor MINI OS: menggambar daftar dari os-ui di GPU dan memasangnya ke panel.
#include <fcntl.h>
#include <linux/fb.h>
#include <sched.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>
#include "common.h"
#include "fsr_pass.h"
#include "bench3d.h"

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
    gpu_open(&t, scr.w, scr.h);
    {
        void *gdpy, *gegl, *ggl, *gnw;
        gpu_handles(&gdpy, &gegl, &ggl, &gnw);
        if (!gpu_is_no_ahb()) fsr_pass_open(gdpy, gegl, ggl, gnw, scr.w, scr.h);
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
        int fresh = r.size > 0;
        int ui_fence = -1;
        if (fresh) {
            if (slot_sync[next]) {
                gpu_slot_fence_wait(slot_sync[next]);
                slot_sync[next] = 0;
            }
            scene_draw(r.list, r.size, t.fbo[next]);
            if (gpu_is_no_ahb()) {
                gpu_readback_slot(next, scr.w, scr.h);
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
            drawn = now_us();
            gpu_screenshot(scr.w, scr.h);
            last = next;
            next = (next + 1) % BUFFERS;
        }
        if (r.flags & REQ_APP) {
            static int told;
            static int scaled;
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
            if (present_app.dst[2] != present_app.src[2] && scaled++ % 20 == 0) {
                printf("APP: panel mengecilkan %ux%u -> %ux%u\n",
                       present_app.src[2], present_app.src[3], present_app.dst[2], present_app.dst[3]);
                fflush(stdout);
            }
            if (display_present_app_fence(last, &present_app, present_fd, fsr_fence, ui_fence, !(r.flags & REQ_APP_SAME))) ack = REPLY_REJECTED;
            ui_fence = -1;
            r.app_fd = -1;
            if (!told++ || ack == REPLY_REJECTED) {
                printf("APP: bidang app %ux%u %s\n", r.app.src[2], r.app.src[3], ack == REPLY_SHOWN ? "tampil" : "ditolak panel");
                fflush(stdout);
            }
        } else if (fresh) {
            if (display_present_fence(last, ui_fence)) ack = REPLY_REJECTED;
            ui_fence = -1;
        } else if (display_release()) {
            ack = REPLY_REJECTED;
        }
        if (ui_fence >= 0) close(ui_fence);
        if (r.app_fd >= 0) close(r.app_fd); // kernel sudah memegang buffernya
        if (fresh) {
            long total = now_us() - start;
            record(drawn - start, total);
            int textures, layers;
            long bytes, tex_us, layer_us, draw_us;
            scene_stats(&textures, &bytes, &layers);
            scene_timings(&tex_us, &layer_us, &draw_us);
            if (total > 25000) {
                printf("LAMBAT: gambar %ld us (tex %ld, layer %ld, scene %ld), total %ld us, %d tekstur (%ld byte), %d lapisan, app %u\n",
                       drawn - start, tex_us, layer_us, draw_us, total, textures, bytes, layers, r.flags & REQ_APP);
                fflush(stdout);
            }
        }
        if (!ipc_reply(ack)) break;
    }
    display_release();
    return 0;
}
