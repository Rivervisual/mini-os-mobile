// Animasi yang jalannya sudah pasti: frame pertama membawa lapisan, frame berikutnya
// praktis hanya posisi. Diputar di sini, satu per refresh, tanpa menunggu OS.
#include <poll.h>
#include <time.h>
#include <unistd.h>
#include "common.h"

extern void display_wait_slot_fence(int buffer) __attribute__((weak));
extern int display_vsync_fd(void) __attribute__((weak));

static void wait_next_vsync(long *last_us) {
    int vfd = display_vsync_fd ? display_vsync_fd() : -1;
    if (vfd >= 0) {
        struct pollfd p = { .fd = vfd, .events = POLLIN };
        if (poll(&p, 1, 25) > 0 && (p.revents & POLLIN)) {
            uint64_t val = 0;
            ssize_t n = read(vfd, &val, sizeof(val));
            (void)n;
        }
    }
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    long now = t.tv_sec * 1000000L + t.tv_nsec / 1000;
    if (*last_us > 0 && now - *last_us < 14000) {
        usleep((useconds_t)(16667 - (now - *last_us)));
        clock_gettime(CLOCK_MONOTONIC, &t);
        now = t.tv_sec * 1000000L + t.tv_nsec / 1000;
    }
    *last_us = now;
}

static long now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

// Permintaan baru menghentikan pemutaran, tetapi lapisan dan tekstur di frame yang
// dilewati tetap diterapkan: os-init menganggap semuanya sudah sampai.
int anim_play(const request *r, const targets *t, int *next, int *last) {
    int frames = 0, stopped = 0;
    char ack = REPLY_SHOWN;
    long start = now_us(), before = start, gap = 0, last_vsync = 0;
    for (size_t at = 0; at + 4 <= r->size;) {
        uint32_t n;
        memcpy(&n, r->list + at, 4);
        if (n > r->size - at - 4) die("deretan frame terpotong", n);
        stopped = stopped || (frames && ipc_pending());
        if (stopped) {
            scene_draw(r->list + at + 4, n, 0);
        } else {
            if (display_wait_slot_fence) display_wait_slot_fence(*next);
            scene_draw(r->list + at + 4, n, t->fbo[*next]);
            gpu_finish();
            if (frames) wait_next_vsync(&last_vsync);
            else last_vsync = now_us();
            if (display_present(*next)) ack = REPLY_REJECTED;
            *last = *next;
            *next = (*next + 1) % BUFFERS;
            long now = now_us();
            if (frames && now - before > gap) gap = now - before;
            before = now;
            if (!frames++ && !ipc_reply(ack)) return 0;
        }
        at += 4 + n;
    }
    if (!frames && !ipc_reply(ack)) return 0;
    printf("ANIMASI: %d frame, %ld ms, jeda terburuk %ld us%s\n", frames, (now_us() - start) / 1000, gap,
           stopped ? " (dihentikan sentuhan)" : "");
    fflush(stdout);
    return 1;
}
