// Komposit frame Android (android_wlegl native_handle_t) langsung di GPU
// memakai AHardwareBuffer_createFromHandle -> EGLImage -> GLES3 texture ke target_fbo.
// Vendor-agnostic (0% magic string SoC): bekerja untuk Mali, Adreno, Exynos, dll.
#include "app_gpu.h"
#include "gl.h"

#include <android/hardware_buffer.h>
#include <dlfcn.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#define APP_GPU_CACHE 8

typedef struct {
    int version;
    int numFds;
    int numInts;
    int data[];
} ag_nh_t;

typedef struct {
    dev_t dev;
    ino_t ino;
    uint32_t w, h, stride_px;
    AHardwareBuffer *ahb;
    EGLImageKHR img;
    GLuint tex;
    unsigned long used;
} ag_slot_t;

static struct {
    int ready;
    int panel_w, panel_h;
    int log_w, log_h;
    EGLDisplay dpy;
    GLuint prog;
    GLuint tex;
    int u_dst, u_uv, u_screen, u_tex;
    PFNEGLCREATEIMAGEKHRPROC create_img;
    PFNEGLDESTROYIMAGEKHRPROC destroy_img;
    PFNGLEGLIMAGETARGETTEXTURE2DOESPROC tex_img;
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC client_buf;
    int (*ahb_from_handle)(const AHardwareBuffer_Desc *, const ag_nh_t *, int32_t, AHardwareBuffer **);
    void (*ahb_release)(AHardwareBuffer *);
    void (*active_tex)(GLenum);
    void (*del_shader)(GLuint);
    void (*get_sh_iv)(GLuint, GLenum, GLint *);
    void (*get_sh_log)(GLuint, GLsizei, GLsizei *, GLchar *);
    ag_slot_t cache[APP_GPU_CACHE];
    unsigned long tick;
    long sum_imp, sum_draw, max_us, count;
} A;

static long ag_now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

static const char *VS_APP =
    "#version 300 es\n"
    "uniform vec4 u_dst;\n"
    "uniform vec4 u_uv;\n"
    "uniform vec2 u_screen;\n"
    "out vec2 v_uv;\n"
    "void main() {\n"
    "  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);\n"
    "  vec2 p = u_dst.xy + c * u_dst.zw;\n"
    "  v_uv = u_uv.xy + c * u_uv.zw;\n"
    "  gl_Position = vec4(p / u_screen * 2.0 - 1.0, 0.0, 1.0);\n"
    "}\n";

static const char *FS_APP =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D u_tex;\n"
    "in vec2 v_uv;\n"
    "out vec4 o;\n"
    "void main() {\n"
    "  o = vec4(texture(u_tex, v_uv).rgb, 1.0);\n"
    "}\n";

static GLuint make_app_prog(void) {
    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    p_glShaderSource(vs, 1, &VS_APP, NULL);
    p_glCompileShader(vs);
    GLint ok = 0;
    A.get_sh_iv(vs, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[256] = {0};
        A.get_sh_log(vs, sizeof(log), NULL, log);
        printf("APP_GPU: vs error: %s\n", log);
        A.del_shader(vs);
        return 0;
    }
    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER);
    p_glShaderSource(fs, 1, &FS_APP, NULL);
    p_glCompileShader(fs);
    A.get_sh_iv(fs, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[256] = {0};
        A.get_sh_log(fs, sizeof(log), NULL, log);
        printf("APP_GPU: fs error: %s\n", log);
        A.del_shader(vs);
        A.del_shader(fs);
        return 0;
    }
    GLuint prog = p_glCreateProgram();
    p_glAttachShader(prog, vs);
    p_glAttachShader(prog, fs);
    p_glLinkProgram(prog);
    A.del_shader(vs);
    A.del_shader(fs);
    p_glGetProgramiv(prog, GL_LINK_STATUS, &ok);
    if (!ok) return 0;
    A.u_dst = p_glGetUniformLocation(prog, "u_dst");
    A.u_uv = p_glGetUniformLocation(prog, "u_uv");
    A.u_screen = p_glGetUniformLocation(prog, "u_screen");
    A.u_tex = p_glGetUniformLocation(prog, "u_tex");
    return prog;
}

void app_gpu_open(void *egl_dpy, void *egl_lib, void *gl_lib, void *nw_lib,
                  int panel_w, int panel_h, int log_w, int log_h) {
    memset(&A, 0, sizeof(A));
    A.dpy = (EGLDisplay)egl_dpy;
    A.panel_w = panel_w;
    A.panel_h = panel_h;
    A.log_w = log_w > 0 ? log_w : panel_w;
    A.log_h = log_h > 0 ? log_h : panel_h;

    if (!egl_lib || !gl_lib || !nw_lib) return;
    A.create_img = (PFNEGLCREATEIMAGEKHRPROC)dlsym(egl_lib, "eglCreateImageKHR");
    A.destroy_img = (PFNEGLDESTROYIMAGEKHRPROC)dlsym(egl_lib, "eglDestroyImageKHR");
    A.tex_img = (PFNGLEGLIMAGETARGETTEXTURE2DOESPROC)dlsym(gl_lib, "glEGLImageTargetTexture2DOES");
    A.ahb_from_handle = dlsym(nw_lib, "AHardwareBuffer_createFromHandle");
    A.ahb_release = dlsym(nw_lib, "AHardwareBuffer_release");
    A.active_tex = dlsym(gl_lib, "glActiveTexture");
    A.del_shader = dlsym(gl_lib, "glDeleteShader");
    A.get_sh_iv = dlsym(gl_lib, "glGetShaderiv");
    A.get_sh_log = dlsym(gl_lib, "glGetShaderInfoLog");
    void *loader = dlopen("/system/lib64/libEGL.so", RTLD_NOW);
    A.client_buf = loader ? (PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC)dlsym(loader, "eglGetNativeClientBufferANDROID") : NULL;

    if (!A.create_img || !A.destroy_img || !A.tex_img || !A.ahb_from_handle || !A.ahb_release ||
        !A.active_tex || !A.del_shader || !A.get_sh_iv || !A.get_sh_log || !A.client_buf) {
        printf("APP_GPU: nonaktif (simbol AHB/EGL tidak lengkap)\n");
        fflush(stdout);
        return;
    }
    A.prog = make_app_prog();
    if (!A.prog) {
        printf("APP_GPU: nonaktif (shader gagal)\n");
        fflush(stdout);
        return;
    }
    p_glGenTextures(1, &A.tex);
    p_glBindTexture(GL_TEXTURE_2D, A.tex);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    A.ready = 1;
    printf("APP_GPU: siap (panel %dx%d, logis %dx%d)\n", A.panel_w, A.panel_h, A.log_w, A.log_h);
    fflush(stdout);
}

int app_gpu_ready(void) { return A.ready; }

static GLuint get_or_import_tex(const app_plane *app,
                               const int *fds, int num_fds,
                               const int32_t *ints, uint32_t num_ints,
                               uint32_t *out_bw, uint32_t *out_bh,
                               EGLImageKHR *out_temp_img) {
    *out_temp_img = NULL;
    *out_bw = app->src[0] + app->src[2];
    *out_bh = app->src[1] + app->src[3];
    if (!fds || num_fds <= 0 || num_fds > MAX_APP_FDS) return 0;
    uint32_t src_w = app->src[2];
    uint32_t src_h = app->src[3];
    uint32_t stride_px = app->stride / 4u;
    if (src_w == 0 || src_h == 0 || stride_px < src_w) return 0;

    // Pilih FD buffer data utama (yang ukurannya >= stride * height) untuk kunci cache LRU.
    int key_fd = fds[0];
    size_t min_bytes = (size_t)app->stride * (size_t)src_h;
    struct stat st = {0};
    int can_cache = 0;
    for (int i = 0; i < num_fds; i++) {
        struct stat s = {0};
        if (fstat(fds[i], &s) == 0 && (size_t)s.st_size >= min_bytes) {
            key_fd = fds[i];
            st = s;
            can_cache = (s.st_ino != 0);
            break;
        }
    }
    if (!can_cache && fstat(key_fd, &st) == 0 && st.st_ino != 0) can_cache = 1;

    if (can_cache) {
        // Cocokkan (dev, ino, stride_px) agar saat swipe-up memotong app->src (mis. 1078x2142),
        // kita tetap memakai texture EGLImage penuh (1080x2142) di cache tanpa re-bind!
        for (int i = 0; i < APP_GPU_CACHE; i++) {
            if (A.cache[i].tex && A.cache[i].dev == st.st_dev && A.cache[i].ino == st.st_ino &&
                A.cache[i].stride_px == stride_px &&
                app->src[0] + app->src[2] <= A.cache[i].w &&
                app->src[1] + app->src[3] <= A.cache[i].h) {
                A.cache[i].used = ++A.tick;
                *out_bw = A.cache[i].w;
                *out_bh = A.cache[i].h;
                return A.cache[i].tex;
            }
        }
    }

    size_t sz = sizeof(ag_nh_t) + ((size_t)num_fds + (size_t)num_ints) * sizeof(int);
    ag_nh_t *nh = (ag_nh_t *)malloc(sz);
    if (!nh) return 0;
    nh->version = (int)sizeof(ag_nh_t);
    nh->numFds = num_fds;
    nh->numInts = (int)num_ints;
    for (int i = 0; i < num_fds; i++) nh->data[i] = fds[i];
    for (uint32_t i = 0; i < num_ints; i++) nh->data[num_fds + (int)i] = ints[i];

    AHardwareBuffer_Desc d = {
        .width = src_w,
        .height = src_h,
        .layers = 1,
        .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        .usage = AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE |
                 AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT |
                 AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN,
        .stride = stride_px,
    };
    AHardwareBuffer *ahb = NULL;
    // method 2 = AHARDWAREBUFFER_CREATE_FROM_HANDLE_METHOD_CLONE (dups fds internally; caller owns fds[]).
    int rc = A.ahb_from_handle(&d, nh, 2, &ahb);
    free(nh);
    if (rc != 0 || !ahb) {
        static int warned = 0;
        if (warned++ < 5) {
            printf("APP_GPU: createFromHandle gagal rc=%d (fds=%d ints=%u %ux%u stride_px=%u)\n",
                   rc, num_fds, num_ints, src_w, src_h, stride_px);
            fflush(stdout);
        }
        return 0;
    }

    const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
    EGLImageKHR img = A.create_img(A.dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, A.client_buf(ahb), ia);
    if (!img) {
        static int warned_e = 0;
        if (warned_e++ < 5) {
            printf("APP_GPU: eglCreateImageKHR gagal\n");
            fflush(stdout);
        }
        A.ahb_release(ahb);
        return 0;
    }

    GLuint tex = 0;
    if (can_cache) {
        int victim = 0;
        for (int i = 1; i < APP_GPU_CACHE; i++) {
            if (!A.cache[i].tex || A.cache[i].used < A.cache[victim].used) victim = i;
        }
        if (A.cache[victim].img) A.destroy_img(A.dpy, A.cache[victim].img);
        if (A.cache[victim].ahb) A.ahb_release(A.cache[victim].ahb);
        if (!A.cache[victim].tex) p_glGenTextures(1, &A.cache[victim].tex);
        tex = A.cache[victim].tex;
        A.active_tex(GL_TEXTURE0);
        p_glBindTexture(GL_TEXTURE_2D, tex);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        // Bind EGLImage ke tekstur slot SEKALI saat import (0% re-bind per-frame!).
        A.tex_img(GL_TEXTURE_2D, img);
        A.cache[victim].dev = st.st_dev;
        A.cache[victim].ino = st.st_ino;
        A.cache[victim].w = src_w;
        A.cache[victim].h = src_h;
        A.cache[victim].stride_px = stride_px;
        A.cache[victim].ahb = ahb;
        A.cache[victim].img = img;
        A.cache[victim].used = ++A.tick;
        printf("APP_GPU: cache slot %d (ino=%lu, %ux%u, stride=%u, fds=%d ints=%u)\n",
               victim, (unsigned long)st.st_ino, src_w, src_h, stride_px, num_fds, num_ints);
        fflush(stdout);
        return tex;
    }

    A.active_tex(GL_TEXTURE0);
    p_glBindTexture(GL_TEXTURE_2D, A.tex);
    A.tex_img(GL_TEXTURE_2D, img);
    *out_temp_img = img;
    return A.tex;
}

int app_gpu_composite(uint32_t target_fbo, const app_plane *app,
                      const int *fds, int num_fds,
                      const int32_t *ints, uint32_t num_ints) {
    if (!A.ready || !target_fbo || !app || !fds || num_fds <= 0 || num_ints == 0) return 0;
    if (app->src[2] == 0 || app->src[3] == 0 || app->dst[2] == 0 || app->dst[3] == 0) return 0;

    long t0 = ag_now_us();
    uint32_t bw = 0, bh = 0;
    EGLImageKHR temp_img = NULL;
    GLuint tex = get_or_import_tex(app, fds, num_fds, ints, num_ints, &bw, &bh, &temp_img);
    if (!tex) return 0;

    A.active_tex(GL_TEXTURE0);
    p_glBindTexture(GL_TEXTURE_2D, tex);
    // Gunakan GL_NEAREST saat 1:1 native (hemat bandwidth ALU/texture unit Mali).
    uint32_t phys_dw = (uint32_t)((uint64_t)app->dst[2] * (uint64_t)A.panel_w / (uint64_t)A.log_w);
    uint32_t phys_dh = (uint32_t)((uint64_t)app->dst[3] * (uint64_t)A.panel_h / (uint64_t)A.log_h);
    GLint filt = (phys_dw == app->src[2] && phys_dh == app->src[3]) ? GL_NEAREST : GL_LINEAR;
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, filt);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, filt);
    long imp_us = ag_now_us() - t0;

    long td0 = ag_now_us();
    p_glBindFramebuffer(GL_FRAMEBUFFER, target_fbo);
    p_glViewport(0, 0, A.panel_w, A.panel_h);
    p_glDisable(GL_SCISSOR_TEST);
    p_glEnable(GL_BLEND);
    // Hanya mengisi area OP_HOLE (DST_ALPHA=0), dan MENJAGA DST_ALPHA=0 agar update frame
    // Android berikutnya (fresh=0) tetap bisa menggambar ulang tanpa redraw UI Mini OS!
    p_glBlendFuncSeparate(GL_ONE_MINUS_DST_ALPHA, GL_DST_ALPHA, GL_ZERO, GL_ONE);
    p_glUseProgram(A.prog);
    p_glUniform1i(A.u_tex, 0);
    p_glUniform2f(A.u_screen, (float)A.log_w, (float)A.log_h);
    p_glUniform4f(A.u_dst, (float)app->dst[0], (float)app->dst[1], (float)app->dst[2], (float)app->dst[3]);
    float tw = (float)(bw > 0 ? bw : (app->src[0] + app->src[2]));
    float th = (float)(bh > 0 ? bh : (app->src[1] + app->src[3]));
    p_glUniform4f(A.u_uv, (float)app->src[0] / tw, (float)app->src[1] / th,
                  (float)app->src[2] / tw, (float)app->src[3] / th);
    p_glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    p_glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    // Tidak lagi memanggil p_glFinish() di sini — main.c yang memanggil 1x gpu_finish() untuk
    // mencegah double pipeline stall di Mali-G76 MC4!
    if (temp_img) {
        p_glFinish();
        A.destroy_img(A.dpy, temp_img);
    }
    long draw_us = ag_now_us() - td0;

    static int dbg_n = 0;
    A.sum_imp += imp_us;
    A.sum_draw += draw_us;
    long tot = imp_us + draw_us;
    if (tot > A.max_us) A.max_us = tot;
    if (dbg_n++ < 5) {
        printf("APP_GPU: imp=%ld draw=%ld tot=%ld us (%ux%u -> %u,%u %ux%u)\n",
               imp_us, draw_us, tot, app->src[2], app->src[3],
               app->dst[0], app->dst[1], app->dst[2], app->dst[3]);
        fflush(stdout);
    }
    if (++A.count == 60) {
        printf("APP_GPU: 60f avg imp=%ld draw=%ld tot=%ld us (max %ld us)\n",
               A.sum_imp / A.count, A.sum_draw / A.count,
               (A.sum_imp + A.sum_draw) / A.count, A.max_us);
        fflush(stdout);
        A.sum_imp = A.sum_draw = A.max_us = A.count = 0;
    }
    return 1;
}
