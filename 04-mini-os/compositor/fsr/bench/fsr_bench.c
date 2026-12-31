// Benchmark hardware ARM64 standalone untuk FSR 1.0 (Bilinear vs EASU vs EASU+RCAS).
// Mengukur: GPU frame time (avg/p95/min/max ms), Max FPS, CPU %, VmRSS RAM, GPU busy %, suhu.
//
// Pemakaian di HP (via USB RNDIS / shell):
//   ./fsr_bench [out_w] [out_h] [frames]     (bawaan: 1280 720 200)
// Env opsional:
//   GFX_EGL=adreno|mali|system               (bawaan: coba adreno -> system libEGL.so)
//   FSR_SHARP=0.2                            (0.0 paling tajam, 1.0 paling lembut)
#include <EGL/egl.h>
#include <GLES3/gl3.h>
#include <android/log.h>
#include <dlfcn.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/resource.h>
#include <time.h>

#include "../fsr.h"
#include "fsr_shaders_gen.h"

static void *egl_lib = NULL;
static void *gl_lib = NULL;
static __eglMustCastToProperFunctionPointerType (*p_eglGetProcAddress)(const char *);

static void *load_sym(void *lib, const char *name) {
    void *f = dlsym(lib, name);
    if (!f && p_eglGetProcAddress) f = (void *)p_eglGetProcAddress(name);
    if (!f) {
        fprintf(stderr, "ERROR: simbol %s tidak ditemukan\n", name);
        exit(1);
    }
    return f;
}

static void *try_dlopen_egl(const char *prefix) {
    const char *env = getenv("GFX_EGL");
    char name[96];
    if (env && strcmp(env, "system") == 0) {
        snprintf(name, sizeof(name), "%s.so", prefix);
        return dlopen(name, RTLD_NOW);
    }
    const char *vendor = (env && env[0]) ? env : "adreno";
    snprintf(name, sizeof(name), "%s_%s.so", prefix, vendor);
    void *h = dlopen(name, RTLD_NOW);
    if (h) return h;
    snprintf(name, sizeof(name), "%s.so", prefix);
    return dlopen(name, RTLD_NOW);
}

// Pointer fungsi GLES3 yang dipakai harness + tabel fsr_gl.
static PFNGLCREATESHADERPROC p_glCreateShader;
static PFNGLSHADERSOURCEPROC p_glShaderSource;
static PFNGLCOMPILESHADERPROC p_glCompileShader;
static PFNGLGETSHADERIVPROC p_glGetShaderiv;
static PFNGLGETSHADERINFOLOGPROC p_glGetShaderInfoLog;
static PFNGLDELETESHADERPROC p_glDeleteShader;
static PFNGLCREATEPROGRAMPROC p_glCreateProgram;
static PFNGLATTACHSHADERPROC p_glAttachShader;
static PFNGLLINKPROGRAMPROC p_glLinkProgram;
static PFNGLGETPROGRAMIVPROC p_glGetProgramiv;
static PFNGLGETPROGRAMINFOLOGPROC p_glGetProgramInfoLog;
static PFNGLDELETEPROGRAMPROC p_glDeleteProgram;
static PFNGLUSEPROGRAMPROC p_glUseProgram;
static PFNGLGETUNIFORMLOCATIONPROC p_glGetUniformLocation;
static PFNGLUNIFORM1IPROC p_glUniform1i;
static PFNGLUNIFORM4FPROC p_glUniform4f;
static PFNGLGENTEXTURESPROC p_glGenTextures;
static PFNGLBINDTEXTUREPROC p_glBindTexture;
static PFNGLACTIVETEXTUREPROC p_glActiveTexture;
static PFNGLTEXIMAGE2DPROC p_glTexImage2D;
static PFNGLTEXPARAMETERIPROC p_glTexParameteri;
static PFNGLDELETETEXTURESPROC p_glDeleteTextures;
static PFNGLGENFRAMEBUFFERSPROC p_glGenFramebuffers;
static PFNGLBINDFRAMEBUFFERPROC p_glBindFramebuffer;
static PFNGLFRAMEBUFFERTEXTURE2DPROC p_glFramebufferTexture2D;
static PFNGLCHECKFRAMEBUFFERSTATUSPROC p_glCheckFramebufferStatus;
static PFNGLDELETEFRAMEBUFFERSPROC p_glDeleteFramebuffers;
static PFNGLVIEWPORTPROC p_glViewport;
static PFNGLDISABLEPROC p_glDisable;
static PFNGLDRAWARRAYSPROC p_glDrawArrays;
static PFNGLFINISHPROC p_glFinish;
static PFNGLREADPIXELSPROC p_glReadPixels;
static PFNGLGETSTRINGPROC p_glGetString;

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

static double rusage_cpu_ms(void) {
    struct rusage ru;
    if (getrusage(RUSAGE_SELF, &ru) != 0) return 0.0;
    double u = (double)ru.ru_utime.tv_sec * 1000.0 + (double)ru.ru_utime.tv_usec / 1000.0;
    double s = (double)ru.ru_stime.tv_sec * 1000.0 + (double)ru.ru_stime.tv_usec / 1000.0;
    return u + s;
}

static long read_proc_kb(const char *path, const char *key) {
    FILE *f = fopen(path, "r");
    if (!f) return -1;
    char line[256];
    size_t klen = strlen(key);
    long val = -1;
    while (fgets(line, sizeof(line), f)) {
        if (strncmp(line, key, klen) == 0) {
            if (sscanf(line + klen, " %ld", &val) == 1) break;
        }
    }
    fclose(f);
    return val;
}

static int read_first_int(const char *path) {
    FILE *f = fopen(path, "r");
    if (!f) return -1;
    int v = -1;
    if (fscanf(f, "%d", &v) != 1) v = -1;
    fclose(f);
    return v;
}

static int read_gpu_busy(void) {
    int v = read_first_int("/sys/class/kgsl/kgsl-3d0/gpu_busy_percentage");
    if (v >= 0) return v;
    return -1;
}

static float read_temp_c(void) {
    const char *zones[] = {
        "/sys/class/thermal/thermal_zone0/temp",
        "/sys/class/thermal/thermal_zone1/temp",
        "/sys/class/thermal/thermal_zone2/temp",
    };
    for (int i = 0; i < 3; i++) {
        int raw = read_first_int(zones[i]);
        if (raw > 0) return (raw > 1000) ? (float)raw / 1000.0f : (float)raw;
    }
    return -1.0f;
}

static int cmp_double(const void *a, const void *b) {
    double da = *(const double *)a;
    double db = *(const double *)b;
    return (da > db) - (da < db);
}

static const char *BILINEAR_FRAG =
    "#version 300 es\n"
    "precision highp float;\n"
    "uniform sampler2D uTex;\n"
    "uniform vec4 uInvOut;\n"
    "out vec4 oColor;\n"
    "void main() {\n"
    "    oColor = texture(uTex, gl_FragCoord.xy * uInvOut.xy);\n"
    "}\n";

static GLuint build_bilinear_prog(void) {
    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    const char *vsrc = FSR_VERT_SRC;
    p_glShaderSource(vs, 1, &vsrc, NULL);
    p_glCompileShader(vs);

    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER);
    p_glShaderSource(fs, 1, &BILINEAR_FRAG, NULL);
    p_glCompileShader(fs);

    GLuint prog = p_glCreateProgram();
    p_glAttachShader(prog, vs);
    p_glAttachShader(prog, fs);
    p_glLinkProgram(prog);
    p_glDeleteShader(vs);
    p_glDeleteShader(fs);
    return prog;
}

static GLuint make_test_texture(int w, int h) {
    size_t sz = (size_t)w * (size_t)h * 4u;
    uint8_t *px = (uint8_t *)malloc(sz);
    if (!px) return 0;
    for (int y = 0; y < h; y++) {
        for (int x = 0; x < w; x++) {
            int checker = ((x >> 3) ^ (y >> 3)) & 1;
            int diag = ((x + y) % 23) < 2;
            int cross = (abs(x - w / 2) < 2 && abs(y - h / 2) < 24) ||
                        (abs(y - h / 2) < 2 && abs(x - w / 2) < 24);
            uint8_t r = (uint8_t)(40 + (x * 160) / w + (checker ? 25 : 0));
            uint8_t g = (uint8_t)(55 + (y * 140) / h + (checker ? 20 : 0));
            uint8_t b = (uint8_t)(120 - (y * 60) / h);
            if (diag) { r = 20; g = 24; b = 28; }
            if (cross) { r = 250; g = 250; b = 245; }
            size_t idx = ((size_t)y * (size_t)w + (size_t)x) * 4u;
            px[idx + 0] = r;
            px[idx + 1] = g;
            px[idx + 2] = b;
            px[idx + 3] = 255;
        }
    }
    GLuint tex = 0;
    p_glGenTextures(1, &tex);
    p_glBindTexture(GL_TEXTURE_2D, tex);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, px);
    free(px);
    return tex;
}

typedef struct {
    double avg_ms, p95_ms, min_ms, max_ms;
    double cpu_pct;
    int gpu_busy;
    uint8_t sample_rgba[4];
} bench_result;

static bench_result run_loop(int frames, double *samples, int out_w, int out_h,
                             void (*draw_fn)(void *), void *ctx) {
    // Warm-up 20 frame agar clock GPU stabil.
    for (int i = 0; i < 20; i++) {
        draw_fn(ctx);
        p_glFinish();
    }

    double t_wall0 = now_ms();
    double t_cpu0 = rusage_cpu_ms();
    double sum = 0.0;
    for (int i = 0; i < frames; i++) {
        double t0 = now_ms();
        draw_fn(ctx);
        p_glFinish();
        double dt = now_ms() - t0;
        samples[i] = dt;
        sum += dt;
    }
    double wall = now_ms() - t_wall0;
    double cpu = rusage_cpu_ms() - t_cpu0;

    bench_result r;
    memset(&r, 0, sizeof(r));
    r.gpu_busy = read_gpu_busy();
    p_glReadPixels(out_w / 2, out_h / 2, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, r.sample_rgba);

    qsort(samples, (size_t)frames, sizeof(double), cmp_double);
    int p95_idx = (int)((double)(frames - 1) * 0.95);
    r.avg_ms = sum / (double)frames;
    r.p95_ms = samples[p95_idx];
    r.min_ms = samples[0];
    r.max_ms = samples[frames - 1];
    r.cpu_pct = (wall > 1e-6) ? (cpu / wall * 100.0) : 0.0;
    return r;
}

typedef struct {
    GLuint prog, tex, dst_fbo;
    int u_tex, u_inv;
    int out_w, out_h;
} bil_ctx;

static void draw_bilinear(void *p) {
    bil_ctx *c = (bil_ctx *)p;
    p_glBindFramebuffer(GL_FRAMEBUFFER, c->dst_fbo);
    p_glViewport(0, 0, c->out_w, c->out_h);
    p_glDisable(GL_BLEND);
    p_glUseProgram(c->prog);
    p_glActiveTexture(GL_TEXTURE0);
    p_glBindTexture(GL_TEXTURE_2D, c->tex);
    p_glUniform1i(c->u_tex, 0);
    p_glUniform4f(c->u_inv, 1.0f / (float)c->out_w, 1.0f / (float)c->out_h, 0.0f, 0.0f);
    p_glDrawArrays(GL_TRIANGLES, 0, 3);
}

typedef struct {
    GLuint prog, tex, dst_fbo;
    int u_tex, u_con0, u_con1;
    int in_w, in_h, out_w, out_h;
    float sharp;
} cas_ctx;

static void draw_fast_cas(void *p) {
    cas_ctx *c = (cas_ctx *)p;
    p_glBindFramebuffer(GL_FRAMEBUFFER, c->dst_fbo);
    p_glViewport(0, 0, c->out_w, c->out_h);
    p_glDisable(GL_BLEND);
    p_glUseProgram(c->prog);
    p_glActiveTexture(GL_TEXTURE0);
    p_glBindTexture(GL_TEXTURE_2D, c->tex);
    p_glUniform1i(c->u_tex, 0);
    p_glUniform4f(c->u_con0, c->sharp, 1.0f / (float)c->out_w, 1.0f / (float)c->out_h, 0.0f);
    p_glUniform4f(c->u_con1, 1.0f / (float)c->in_w, 1.0f / (float)c->in_h, 0.0f, 0.0f);
    p_glDrawArrays(GL_TRIANGLES, 0, 3);
}

static GLuint build_prog_pair(const char *fs_src) {
    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    const char *vsrc = FSR_VERT_SRC;
    p_glShaderSource(vs, 1, &vsrc, NULL);
    p_glCompileShader(vs);

    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER);
    p_glShaderSource(fs, 1, &fs_src, NULL);
    p_glCompileShader(fs);

    GLuint prog = p_glCreateProgram();
    p_glAttachShader(prog, vs);
    p_glAttachShader(prog, fs);
    p_glLinkProgram(prog);
    p_glDeleteShader(vs);
    p_glDeleteShader(fs);
    return prog;
}

typedef struct {
    fsr_state *fsr;
    GLuint tex, dst_fbo;
} fsr_ctx;

static void draw_fsr(void *p) {
    fsr_ctx *c = (fsr_ctx *)p;
    fsr_dispatch(c->fsr, c->tex, c->dst_fbo);
}

static void print_row(const char *preset, int iw, int ih, const char *method, bench_result r) {
    double max_fps = (r.avg_ms > 1e-6) ? (1000.0 / r.avg_ms) : 0.0;
    printf("%-14s %4dx%-4d %-14s %7.2f %7.2f %8.1f %6.1f%% ",
           preset, iw, ih, method, r.avg_ms, r.p95_ms, max_fps, r.cpu_pct);
    if (r.gpu_busy >= 0) printf("%4d%% ", r.gpu_busy);
    else                 printf("  N/A ");
    printf("rgb(%3u,%3u,%3u)\n", r.sample_rgba[0], r.sample_rgba[1], r.sample_rgba[2]);
}

int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    // Hindari hang di chroot tanpa /dev/socket/logdw (sama seperti compositor/gpu.c).
    __android_log_set_logger(__android_log_stderr_logger);
    int out_w = (argc > 1) ? atoi(argv[1]) : 1280;
    int out_h = (argc > 2) ? atoi(argv[2]) : 720;
    int frames = (argc > 3) ? atoi(argv[3]) : 200;
    float sharp = getenv("FSR_SHARP") ? (float)atof(getenv("FSR_SHARP")) : 0.2f;
    if (out_w < 64 || out_h < 64 || frames < 10) {
        fprintf(stderr, "Argumen tidak valid. Contoh: ./fsr_bench 1280 720 200\n");
        return 2;
    }

    egl_lib = try_dlopen_egl("libEGL");
    gl_lib = try_dlopen_egl("libGLESv2");
    if (!egl_lib || !gl_lib) {
        fprintf(stderr, "ERROR: gagal dlopen libEGL/libGLESv2 (%s)\n", dlerror());
        return 1;
    }
    p_eglGetProcAddress = (__typeof__(p_eglGetProcAddress))dlsym(egl_lib, "eglGetProcAddress");

#define EGL_FN(n) __typeof__(&n) p_##n = (__typeof__(&n))load_sym(egl_lib, #n)
    EGL_FN(eglGetDisplay);
    EGL_FN(eglInitialize);
    EGL_FN(eglChooseConfig);
    EGL_FN(eglCreateContext);
    EGL_FN(eglCreatePbufferSurface);
    EGL_FN(eglMakeCurrent);
    EGL_FN(eglDestroyContext);
    EGL_FN(eglDestroySurface);
    EGL_FN(eglTerminate);

    EGLDisplay dpy = p_eglGetDisplay(EGL_DEFAULT_DISPLAY);
    if (!p_eglInitialize(dpy, NULL, NULL)) {
        fprintf(stderr, "ERROR: eglInitialize gagal\n");
        return 1;
    }
    const EGLint cfg_attr[] = {
        EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT,
        EGL_SURFACE_TYPE, EGL_PBUFFER_BIT,
        EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8,
        EGL_NONE
    };
    EGLConfig cfg;
    EGLint ncfg = 0;
    if (!p_eglChooseConfig(dpy, cfg_attr, &cfg, 1, &ncfg) || !ncfg) {
        fprintf(stderr, "ERROR: eglChooseConfig gagal\n");
        return 1;
    }
    const EGLint ctx_attr[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    const EGLint pb_attr[] = {EGL_WIDTH, 16, EGL_HEIGHT, 16, EGL_NONE};
    EGLContext ctx = p_eglCreateContext(dpy, cfg, EGL_NO_CONTEXT, ctx_attr);
    EGLSurface pb = p_eglCreatePbufferSurface(dpy, cfg, pb_attr);
    if (!ctx || !p_eglMakeCurrent(dpy, pb, pb, ctx)) {
        fprintf(stderr, "ERROR: gagal membuat konteks GLES 3.0\n");
        return 1;
    }

#define GL_FN(n) p_##n = (__typeof__(&n))load_sym(gl_lib, #n)
    GL_FN(glCreateShader);
    GL_FN(glShaderSource);
    GL_FN(glCompileShader);
    GL_FN(glGetShaderiv);
    GL_FN(glGetShaderInfoLog);
    GL_FN(glDeleteShader);
    GL_FN(glCreateProgram);
    GL_FN(glAttachShader);
    GL_FN(glLinkProgram);
    GL_FN(glGetProgramiv);
    GL_FN(glGetProgramInfoLog);
    GL_FN(glDeleteProgram);
    GL_FN(glUseProgram);
    GL_FN(glGetUniformLocation);
    GL_FN(glUniform1i);
    GL_FN(glUniform4f);
    GL_FN(glGenTextures);
    GL_FN(glBindTexture);
    GL_FN(glActiveTexture);
    GL_FN(glTexImage2D);
    GL_FN(glTexParameteri);
    GL_FN(glDeleteTextures);
    GL_FN(glGenFramebuffers);
    GL_FN(glBindFramebuffer);
    GL_FN(glFramebufferTexture2D);
    GL_FN(glCheckFramebufferStatus);
    GL_FN(glDeleteFramebuffers);
    GL_FN(glViewport);
    GL_FN(glDisable);
    GL_FN(glDrawArrays);
    GL_FN(glFinish);
    GL_FN(glReadPixels);
    GL_FN(glGetString);

    printf("=== FSR 1.0 Hardware Benchmark ===\n");
    printf("GPU    : %s\n", (const char *)p_glGetString(GL_RENDERER));
    printf("GLES   : %s\n", (const char *)p_glGetString(GL_VERSION));
    printf("Output : %dx%d | Frames: %d (+20 warmup) | Sharpness: %.2f\n", out_w, out_h, frames, sharp);
    printf("MemAvail: %ld MB | Temp awal: %.1f C\n",
           read_proc_kb("/proc/meminfo", "MemAvailable:") / 1024, read_temp_c());

    // Target FBO output ukuran layar penuh.
    GLuint dst_tex = 0, dst_fbo = 0;
    p_glGenTextures(1, &dst_tex);
    p_glBindTexture(GL_TEXTURE_2D, dst_tex);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, out_w, out_h, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    p_glGenFramebuffers(1, &dst_fbo);
    p_glBindFramebuffer(GL_FRAMEBUFFER, dst_fbo);
    p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, dst_tex, 0);

    GLuint bil_prog = build_bilinear_prog();
    int u_bil_tex = p_glGetUniformLocation(bil_prog, "uTex");
    int u_bil_inv = p_glGetUniformLocation(bil_prog, "uInvOut");

    GLuint cas_prog = build_prog_pair(FSR_FAST_CAS_SRC);
    int u_cas_tex = p_glGetUniformLocation(cas_prog, "uInputTex");
    int u_cas_con0 = p_glGetUniformLocation(cas_prog, "uCon0");
    int u_cas_con1 = p_glGetUniformLocation(cas_prog, "uCon1");

    GLuint casu_prog = build_prog_pair(FSR_FAST_CAS_ULTRA_SRC);
    int u_casu_tex = p_glGetUniformLocation(casu_prog, "uInputTex");
    int u_casu_con0 = p_glGetUniformLocation(casu_prog, "uCon0");
    int u_casu_con1 = p_glGetUniformLocation(casu_prog, "uCon1");

    GLuint cas3_prog = build_prog_pair(FSR_FAST_CAS_3TAP_SRC);
    int u_cas3_tex = p_glGetUniformLocation(cas3_prog, "uInputTex");
    int u_cas3_con0 = p_glGetUniformLocation(cas3_prog, "uCon0");
    int u_cas3_con1 = p_glGetUniformLocation(cas3_prog, "uCon1");

    fsr_gl fgl = {
        .create_shader = p_glCreateShader,
        .shader_source = p_glShaderSource,
        .compile_shader = p_glCompileShader,
        .get_shader_iv = p_glGetShaderiv,
        .get_shader_info_log = p_glGetShaderInfoLog,
        .delete_shader = p_glDeleteShader,
        .create_program = p_glCreateProgram,
        .attach_shader = p_glAttachShader,
        .link_program = p_glLinkProgram,
        .get_program_iv = p_glGetProgramiv,
        .get_program_info_log = p_glGetProgramInfoLog,
        .delete_program = p_glDeleteProgram,
        .use_program = p_glUseProgram,
        .get_uniform_location = p_glGetUniformLocation,
        .uniform_1i = p_glUniform1i,
        .uniform_4f = p_glUniform4f,
        .gen_textures = p_glGenTextures,
        .bind_texture = p_glBindTexture,
        .active_texture = p_glActiveTexture,
        .tex_image_2d = p_glTexImage2D,
        .tex_parameter_i = p_glTexParameteri,
        .delete_textures = p_glDeleteTextures,
        .gen_framebuffers = p_glGenFramebuffers,
        .bind_framebuffer = p_glBindFramebuffer,
        .framebuffer_texture_2d = p_glFramebufferTexture2D,
        .check_framebuffer_status = p_glCheckFramebufferStatus,
        .delete_framebuffers = p_glDeleteFramebuffers,
        .viewport = p_glViewport,
        .disable = p_glDisable,
        .draw_arrays = p_glDrawArrays,
    };

    long rss_before = read_proc_kb("/proc/self/status", "VmRSS:");
    fsr_state fsr;
    fsr_config fcfg = {
        .in_w = out_w, .in_h = out_h,
        .out_w = out_w, .out_h = out_h,
        .sharpness = sharp, .enable_rcas = 1, .use_linear_luma = 0,
    };
    char err[512] = {0};
    if (fsr_init(&fsr, &fgl, &fcfg, FSR_VERT_SRC, FSR_EASU_SRC, FSR_RCAS_SRC, err, sizeof(err)) != 0) {
        fprintf(stderr, "ERROR: fsr_init gagal: %s\n", err);
        return 1;
    }
    p_glFinish();
    long rss_after = read_proc_kb("/proc/self/status", "VmRSS:");
    printf("RAM fsr_init: +%ld KB (VmRSS %ld KB -> %ld KB) | mid_tex teoritis: %.2f MB\n\n",
           (rss_after >= 0 && rss_before >= 0) ? (rss_after - rss_before) : 0,
           rss_before, rss_after,
           (double)out_w * (double)out_h * 4.0 / (1024.0 * 1024.0));

    printf("%-14s %-9s %-14s %7s %7s %8s %7s %5s %s\n",
           "Preset", "Input", "Method", "Avg(ms)", "p95(ms)", "Max FPS", "CPU%", "GPU%", "CenterPx");
    printf("---------------------------------------------------------------------------------------\n");

    double *samples = (double *)malloc((size_t)frames * sizeof(double));
    const struct { const char *name; fsr_preset p; } presets[] = {
        {"Ultra Quality", FSR_PRESET_ULTRA_QUALITY},
        {"Quality",       FSR_PRESET_QUALITY},
        {"Balanced",      FSR_PRESET_BALANCED},
        {"Performance",   FSR_PRESET_PERFORMANCE},
    };

    fsr_state fsr16;
    if (fsr_init(&fsr16, &fgl, &fcfg, FSR_VERT_SRC, FSR_EASU_FP16_SRC, FSR_RCAS_FP16_SRC, err, sizeof(err)) != 0) {
        fprintf(stderr, "ERROR: fsr16 init gagal: %s\n", err);
        return 1;
    }

    fsr_state fsr31;
    int has_es31 = (fsr_init(&fsr31, &fgl, &fcfg, FSR_VERT_SRC, FSR_EASU_ES31_SRC, FSR_RCAS_FP16_SRC, err, sizeof(err)) == 0);
    if (!has_es31) {
        fprintf(stderr, "WARN: EASU ES3.1 tidak didukung: %s\n", err);
    }

    for (size_t i = 0; i < 4; i++) {
        int iw = 0, ih = 0;
        fsr_compute_render_size(out_w, out_h, presets[i].p, &iw, &ih);
        GLuint in_tex = make_test_texture(iw, ih);

        bil_ctx bc = {bil_prog, in_tex, dst_fbo, u_bil_tex, u_bil_inv, out_w, out_h};
        print_row(presets[i].name, iw, ih, "Bilinear",
                  run_loop(frames, samples, out_w, out_h, draw_bilinear, &bc));

        cas_ctx c3 = {cas3_prog, in_tex, dst_fbo, u_cas3_tex, u_cas3_con0, u_cas3_con1, iw, ih, out_w, out_h, 0.7f};
        print_row(presets[i].name, iw, ih, "FastCAS 3tap",
                  run_loop(frames, samples, out_w, out_h, draw_fast_cas, &c3));

        cas_ctx cu = {casu_prog, in_tex, dst_fbo, u_casu_tex, u_casu_con0, u_casu_con1, iw, ih, out_w, out_h, 0.7f};
        print_row(presets[i].name, iw, ih, "FastCAS Ultra",
                  run_loop(frames, samples, out_w, out_h, draw_fast_cas, &cu));

        cas_ctx cc = {cas_prog, in_tex, dst_fbo, u_cas_tex, u_cas_con0, u_cas_con1, iw, ih, out_w, out_h, 0.7f};
        print_row(presets[i].name, iw, ih, "FastCAS 5t",
                  run_loop(frames, samples, out_w, out_h, draw_fast_cas, &cc));

        if (has_es31) {
            fcfg.in_w = iw; fcfg.in_h = ih; fcfg.enable_rcas = 0;
            fsr_update_config(&fsr31, &fcfg);
            fsr_ctx fc31 = {&fsr31, in_tex, dst_fbo};
            print_row(presets[i].name, iw, ih, "EASU es31",
                      run_loop(frames, samples, out_w, out_h, draw_fsr, &fc31));
        }

        p_glDeleteTextures(1, &in_tex);
    }
    if (has_es31) fsr_destroy(&fsr31);
    p_glDeleteProgram(cas3_prog);
    p_glDeleteProgram(casu_prog);
    p_glDeleteProgram(cas_prog);

    printf("\nTemp akhir: %.1f C | MemAvail akhir: %ld MB\n",
           read_temp_c(), read_proc_kb("/proc/meminfo", "MemAvailable:") / 1024);

    free(samples);
    fsr_destroy(&fsr);
    p_glDeleteProgram(bil_prog);
    p_glDeleteTextures(1, &dst_tex);
    p_glDeleteFramebuffers(1, &dst_fbo);
    p_eglDestroyContext(dpy, ctx);
    p_eglDestroySurface(dpy, pb);
    p_eglTerminate(dpy);
    return 0;
}
