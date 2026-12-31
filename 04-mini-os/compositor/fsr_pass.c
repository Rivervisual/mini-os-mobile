// FastCAS 3-tap & FastCAS Ultra 5-tap untuk frame app DockDroid (REQ_APP).
// Jalur 1 (zero-copy): EGL_EXT_image_dma_buf_import (Mali-G76 / DRM).
// Jalur 2 (zero-copy): Qualcomm qdgralloc 1-FD -> AHardwareBuffer_createFromHandle(method=2)
//                      -> EGL_ANDROID_image_native_buffer (Adreno 505 KGSL, ~1.5 ms, 0% mmap!).
// Default: off (0.0 ms GPU, zero-copy langsung ke MDP5).
// Live toggle: /mnt/fsr_mode ("off" | "3tap" | "ultra"), /mnt/fsr_sharp ("0".."100").
#include "fsr_pass.h"
#include "common.h"
#include "gl.h"

#include <android/hardware_buffer.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <sys/stat.h>
#include <time.h>
#include <unistd.h>

#define DRM_FMT_ABGR8888 0x34324241u // RGBA in memory
#define DRM_FMT_ARGB8888 0x34325241u // BGRA in memory

#define EGL_LINUX_DMA_BUF_EXT            0x3270
#define EGL_LINUX_DRM_FOURCC_EXT         0x3271
#define EGL_DMA_BUF_PLANE0_FD_EXT        0x3272
#define EGL_DMA_BUF_PLANE0_OFFSET_EXT    0x3273
#define EGL_DMA_BUF_PLANE0_PITCH_EXT     0x3274

#define PATH_NONE    0
#define PATH_DMABUF  1
#define PATH_QCOM_ZC 2

#define FSR_BUFS 2
#define ZC_CACHE 8
#define MODE_OFF   0
#define MODE_3TAP  1
#define MODE_ULTRA 2

typedef struct { int version, numFds, numInts; int data[]; } fsr_nh_t;

typedef struct {
    dev_t dev;
    ino_t ino;
    uint32_t w, h, stride_px;
    AHardwareBuffer *ahb;
    EGLImageKHR img;
    unsigned long used;
} zc_slot_t;

static struct {
    int ready;
    int path;
    int mode;
    int last_mode;
    int has_cached;
    int last_idx;
    int out_w, out_h;
    int idx;
    float sharp;
    float last_sharp;
    time_t last_poll;
    GLuint fbo[FSR_BUFS];
    int fd[FSR_BUFS];
    void *slot_sync[FSR_BUFS];
    uint32_t stride_bytes;
    GLuint src_tex;
    GLuint prog_3tap, prog_ultra;
    int u_tex[2], u_c0[2], u_c1[2];
    EGLDisplay dpy;
    PFNEGLCREATEIMAGEKHRPROC create_img;
    PFNEGLDESTROYIMAGEKHRPROC destroy_img;
    PFNGLEGLIMAGETARGETTEXTURE2DOESPROC tex_img;
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC client_buf;
    int (*ahb_from_handle)(const AHardwareBuffer_Desc *, const fsr_nh_t *, int32_t, AHardwareBuffer **);
    int (*ahb_alloc)(const AHardwareBuffer_Desc *, AHardwareBuffer **);
    void (*ahb_desc)(const AHardwareBuffer *, AHardwareBuffer_Desc *);
    const fsr_nh_t *(*ahb_get_nh)(const AHardwareBuffer *);
    void (*ahb_release)(AHardwareBuffer *);
    void (*active_tex)(GLenum);
    void (*del_shader)(GLuint);
    void (*get_sh_iv)(GLuint, GLenum, GLint *);
    void (*get_sh_log)(GLuint, GLsizei, GLsizei *, GLchar *);
    // Template qdgralloc dicocokkan PERSIS dengan (src_w, src_h) frame masuk (di-cache per resolusi).
    AHardwareBuffer *meta_bm;
    fsr_nh_t *meta_tpl;
    size_t meta_tpl_size;
    int meta_fd;
    uint32_t meta_w, meta_h, meta_stride_px;
    // Cache EGLImage+AHB per buffer (st_dev, st_ino) untuk mencegah leak handle qdgralloc.
    zc_slot_t zc[ZC_CACHE];
    unsigned long zc_tick;
    long sum_imp, sum_draw, max_us, count;
    long fps_t0;
    int fps_frames;
} S;

static long now_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

static const char *path_name(int p) {
    return (p == PATH_DMABUF) ? "dmabuf" : (p == PATH_QCOM_ZC) ? "qcom-zc" : "none";
}

static const char *VS_FULL =
    "#version 300 es\n"
    "void main() {\n"
    "  vec2 p = vec2((gl_VertexID==1)?3.0:-1.0, (gl_VertexID==2)?3.0:-1.0);\n"
    "  gl_Position = vec4(p, 0.0, 1.0);\n"
    "}\n";

static const char *FS_3TAP =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uInputTex;\n"
    "uniform highp vec4 uCon0;\n"
    "uniform highp vec4 uCon1;\n"
    "out mediump vec4 oColor;\n"
    "mediump vec3 tap(highp vec2 uv) {\n"
    "  mediump vec3 c = texture(uInputTex, uv).rgb;\n"
    "  return (uCon1.z > 0.5) ? c.bgr : c;\n"
    "}\n"
    "void main() {\n"
    "  highp vec2 uv = gl_FragCoord.xy * uCon0.yz;\n"
    "  highp vec2 od = uCon1.xy * 0.70;\n"
    "  mediump vec3 e = tap(uv);\n"
    "  mediump vec3 a = tap(uv - od);\n"
    "  mediump vec3 c = tap(uv + od);\n"
    "  mediump vec3 mn = min(min(a, c), e);\n"
    "  mediump vec3 mx = max(max(a, c), e);\n"
    "  mediump float k = 0.45 + 0.85 * uCon0.x;\n"
    "  oColor = vec4(clamp(e + (e - (a + c) * 0.5) * k, mn, mx), 1.0);\n"
    "}\n";

static const char *FS_ULTRA =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uInputTex;\n"
    "uniform highp vec4 uCon0;\n"
    "uniform highp vec4 uCon1;\n"
    "out mediump vec4 oColor;\n"
    "mediump vec3 tap(highp vec2 uv) {\n"
    "  mediump vec3 c = texture(uInputTex, uv).rgb;\n"
    "  return (uCon1.z > 0.5) ? c.bgr : c;\n"
    "}\n"
    "void main() {\n"
    "  highp vec2 uv = gl_FragCoord.xy * uCon0.yz;\n"
    "  highp vec2 ox = vec2(uCon1.x * 0.75, 0.0);\n"
    "  highp vec2 oy = vec2(0.0, uCon1.y * 0.75);\n"
    "  mediump vec3 e = tap(uv);\n"
    "  mediump vec3 b = tap(uv - oy);\n"
    "  mediump vec3 d = tap(uv - ox);\n"
    "  mediump vec3 f = tap(uv + ox);\n"
    "  mediump vec3 h = tap(uv + oy);\n"
    "  mediump vec3 avg = (b + d + f + h) * 0.25;\n"
    "  mediump vec3 mn = min(min(b, d), min(f, min(h, e)));\n"
    "  mediump vec3 mx = max(max(b, d), max(f, max(h, e)));\n"
    "  mediump float k = (0.35 + 0.85 * uCon0.x) * (1.0 - min((mx.g - mn.g) * 1.1, 0.65));\n"
    "  oColor = vec4(clamp(e + (e - avg) * k, mn, mx), 1.0);\n"
    "}\n";

static int parse_mode(const char *s) {
    if (!s) return MODE_OFF;
    if (strncmp(s, "3tap", 4) == 0) return MODE_3TAP;
    if (strncmp(s, "ultra", 5) == 0) return MODE_ULTRA;
    return MODE_OFF;
}

static void write_fps_file(int fps) {
    FILE *f = fopen("/mnt/fsr_fps", "w");
    if (f) { fprintf(f, "%d\n", fps); fclose(f); }
}

static void fsr_pass_tick_frame(int new_frame) {
    long now = now_us();
    if (S.fps_t0 == 0) { S.fps_t0 = now; S.fps_frames = 0; }
    if (new_frame) S.fps_frames++;
    long dt = now - S.fps_t0;
    if (dt >= 500000L) {
        int fps = (int)((long)S.fps_frames * 1000000L / dt);
        write_fps_file(fps);
        S.fps_t0 = now;
        S.fps_frames = 0;
    }
}

void fsr_pass_tick_fps(void) {
    fsr_pass_tick_frame(1);
}

static void poll_mode(void) {
    time_t now = time(NULL);
    if (now == S.last_poll) return;
    S.last_poll = now;
    int changed = 0;
    FILE *f = fopen("/mnt/fsr_mode", "r");
    if (f) {
        char buf[32] = {0};
        if (fgets(buf, sizeof(buf), f)) {
            int next = parse_mode(buf);
            if (next != S.mode) { S.mode = next; changed = 1; }
        }
        fclose(f);
    }
    FILE *fs = fopen("/mnt/fsr_sharp", "r");
    if (fs) {
        char sbuf[32] = {0};
        if (fgets(sbuf, sizeof(sbuf), fs)) {
            float v = (float)atof(sbuf);
            if (v > 1.0f) v /= 100.0f;
            if (v < 0.0f) v = 0.0f;
            if (v > 1.0f) v = 1.0f;
            if (v != S.sharp) { S.sharp = v; changed = 1; }
        }
        fclose(fs);
    }
    if (changed) {
        S.has_cached = 0;
        printf("FSR: mode -> %s (path=%s, sharp=%.2f)\n",
               S.mode == MODE_3TAP ? "3tap" : S.mode == MODE_ULTRA ? "ultra" : "off",
               path_name(S.path), S.sharp);
        fflush(stdout);
    }
}

static GLuint make_prog(const char *fs_src, int slot) {
    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    p_glShaderSource(vs, 1, &VS_FULL, NULL);
    p_glCompileShader(vs);
    GLint ok = 0;
    S.get_sh_iv(vs, GL_COMPILE_STATUS, &ok);
    if (!ok) return 0;

    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER);
    p_glShaderSource(fs, 1, &fs_src, NULL);
    p_glCompileShader(fs);
    S.get_sh_iv(fs, GL_COMPILE_STATUS, &ok);
    if (!ok) {
        char log[256] = {0};
        S.get_sh_log(fs, sizeof(log), NULL, log);
        printf("FSR: shader error: %s\n", log);
        S.del_shader(vs);
        S.del_shader(fs);
        return 0;
    }
    GLuint prog = p_glCreateProgram();
    p_glAttachShader(prog, vs);
    p_glAttachShader(prog, fs);
    p_glLinkProgram(prog);
    S.del_shader(vs);
    S.del_shader(fs);
    p_glGetProgramiv(prog, GL_LINK_STATUS, &ok);
    if (!ok) return 0;

    S.u_tex[slot] = p_glGetUniformLocation(prog, "uInputTex");
    S.u_c0[slot]  = p_glGetUniformLocation(prog, "uCon0");
    S.u_c1[slot]  = p_glGetUniformLocation(prog, "uCon1");
    return prog;
}

void fsr_pass_open(void *egl_dpy, void *egl_lib, void *gl_lib, void *nw_lib, int out_w, int out_h) {
    memset(&S, 0, sizeof(S));
    S.dpy = (EGLDisplay)egl_dpy;
    S.out_w = out_w;
    S.out_h = out_h;
    S.meta_fd = -1;
    S.sharp = (float)atof(setting("GFX_FSR_SHARP", "0.70"));
    if (S.sharp < 0.0f) S.sharp = 0.0f;
    if (S.sharp > 1.0f) S.sharp = 1.0f;
    S.mode = parse_mode(setting("GFX_FSR", "off"));
    S.last_mode = S.mode;
    S.last_sharp = S.sharp;

    __typeof__(&eglQueryString) qstr = dlsym(egl_lib, "eglQueryString");
    const char *exts = qstr ? qstr(S.dpy, EGL_EXTENSIONS) : "";
    int has_dmabuf = (exts && strstr(exts, "EGL_EXT_image_dma_buf_import") != NULL);

    S.create_img = (PFNEGLCREATEIMAGEKHRPROC)dlsym(egl_lib, "eglCreateImageKHR");
    S.destroy_img = (PFNEGLDESTROYIMAGEKHRPROC)dlsym(egl_lib, "eglDestroyImageKHR");
    S.tex_img = (PFNGLEGLIMAGETARGETTEXTURE2DOESPROC)dlsym(gl_lib, "glEGLImageTargetTexture2DOES");
    S.active_tex = dlsym(gl_lib, "glActiveTexture");
    S.del_shader = dlsym(gl_lib, "glDeleteShader");
    S.get_sh_iv = dlsym(gl_lib, "glGetShaderiv");
    S.get_sh_log = dlsym(gl_lib, "glGetShaderInfoLog");
    PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC rb_img =
        (PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC)dlsym(gl_lib, "glEGLImageTargetRenderbufferStorageOES");

    __typeof__(&AHardwareBuffer_allocate) alloc = dlsym(nw_lib, "AHardwareBuffer_allocate");
    __typeof__(&AHardwareBuffer_describe) desc = dlsym(nw_lib, "AHardwareBuffer_describe");
    const fsr_nh_t *(*get_nh)(const AHardwareBuffer *) = dlsym(nw_lib, "AHardwareBuffer_getNativeHandle");
    S.ahb_from_handle = dlsym(nw_lib, "AHardwareBuffer_createFromHandle");
    S.ahb_release = dlsym(nw_lib, "AHardwareBuffer_release");
    void *loader = dlopen("/system/lib64/libEGL.so", RTLD_NOW);
    S.client_buf = loader ? (PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC)dlsym(loader, "eglGetNativeClientBufferANDROID") : NULL;

    if (!S.create_img || !S.destroy_img || !S.tex_img || !S.active_tex || !S.del_shader ||
        !S.get_sh_iv || !S.get_sh_log || !rb_img || !alloc || !desc || !get_nh || !S.client_buf) {
        printf("FSR: nonaktif (simbol EGL/AHB tidak lengkap)\n");
        fflush(stdout);
        return;
    }

    S.ahb_alloc = alloc;
    S.ahb_desc = desc;
    S.ahb_get_nh = get_nh;

    if (has_dmabuf) {
        S.path = PATH_DMABUF;
    } else if (S.ahb_from_handle && S.ahb_release) {
        // Template qdgralloc dialokasikan lazily sesuai (src_w, src_h) frame app pertama.
        S.path = PATH_QCOM_ZC;
    }

    if (S.path == PATH_NONE) {
        printf("FSR: nonaktif (tidak ada jalur zero-copy EGL dmabuf / qdgralloc)\n");
        fflush(stdout);
        return;
    }

    S.prog_3tap  = make_prog(FS_3TAP, 0);
    S.prog_ultra = make_prog(FS_ULTRA, 1);
    if (!S.prog_3tap || !S.prog_ultra) {
        printf("FSR: nonaktif (gagal compile shader)\n");
        fflush(stdout);
        return;
    }

    p_glGenTextures(1, &S.src_tex);
    p_glBindTexture(GL_TEXTURE_2D, S.src_tex);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);

    for (int i = 0; i < FSR_BUFS; i++) {
        AHardwareBuffer_Desc d = {
            .width = (uint32_t)out_w,
            .height = (uint32_t)out_h,
            .layers = 1,
            .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
            .usage = AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT |
                     AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE |
                     AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN |
                     AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY,
        };
        AHardwareBuffer *buf = NULL;
        if (alloc(&d, &buf) != 0) {
            printf("FSR: AHB alloc gagal\n");
            fflush(stdout);
            return;
        }
        desc(buf, &d);
        S.stride_bytes = d.stride * 4u;
        S.fd[i] = get_nh(buf)->data[0];

        const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
        EGLImageKHR img = S.create_img(S.dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, S.client_buf(buf), ia);
        if (!img) {
            printf("FSR: eglCreateImageKHR output gagal\n");
            fflush(stdout);
            return;
        }
        GLuint rb = 0;
        p_glGenRenderbuffers(1, &rb);
        p_glBindRenderbuffer(GL_RENDERBUFFER, rb);
        rb_img(GL_RENDERBUFFER, img);
        p_glGenFramebuffers(1, &S.fbo[i]);
        p_glBindFramebuffer(GL_FRAMEBUFFER, S.fbo[i]);
        p_glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb);
        if (p_glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE) {
            printf("FSR: FBO tidak lengkap\n");
            fflush(stdout);
            return;
        }
    }

    S.ready = 1;
    printf("FSR: siap (mode=%s, path=%s, sharp=%.2f, out=%dx%d)\n",
           S.mode == MODE_3TAP ? "3tap" : S.mode == MODE_ULTRA ? "ultra" : "off",
           path_name(S.path), S.sharp, out_w, out_h);
    fflush(stdout);
}

static void clear_zc_cache(void) {
    for (int i = 0; i < ZC_CACHE; i++) {
        if (S.zc[i].img) { S.destroy_img(S.dpy, S.zc[i].img); S.zc[i].img = NULL; }
        if (S.zc[i].ahb) { S.ahb_release(S.zc[i].ahb); S.zc[i].ahb = NULL; }
        S.zc[i].ino = 0;
        S.zc[i].used = 0;
    }
}

static int ensure_qcom_meta(uint32_t src_w, uint32_t src_h) {
    if (S.meta_tpl && S.meta_fd >= 0 && S.meta_w == src_w && S.meta_h == src_h) {
        return 1;
    }
    clear_zc_cache();
    if (S.meta_fd >= 0) { close(S.meta_fd); S.meta_fd = -1; }
    free(S.meta_tpl); S.meta_tpl = NULL; S.meta_tpl_size = 0;
    if (S.meta_bm) { S.ahb_release(S.meta_bm); S.meta_bm = NULL; }

    AHardwareBuffer_Desc dm = {
        .width = src_w, .height = src_h, .layers = 1,
        .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        .usage = AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN,
    };
    AHardwareBuffer *bm = NULL;
    if (S.ahb_alloc(&dm, &bm) != 0 || !bm) return 0;
    S.ahb_desc(bm, &dm);
    const fsr_nh_t *nhm = S.ahb_get_nh(bm);
    if (!nhm || nhm->numFds < 2 || nhm->numInts < 20 || nhm->data[nhm->numFds] != 0x676d736d) {
        S.ahb_release(bm);
        return 0;
    }
    size_t sz = sizeof(fsr_nh_t) + (size_t)(nhm->numFds + nhm->numInts) * sizeof(int);
    fsr_nh_t *tpl = (fsr_nh_t *)malloc(sz);
    if (!tpl) { S.ahb_release(bm); return 0; }
    int mfd = dup(nhm->data[1]);
    if (mfd < 0) { free(tpl); S.ahb_release(bm); return 0; }
    memcpy(tpl, nhm, sz);
    S.meta_bm = bm;
    S.meta_tpl = tpl;
    S.meta_tpl_size = sz;
    S.meta_fd = mfd;
    S.meta_w = src_w;
    S.meta_h = src_h;
    S.meta_stride_px = dm.stride;
    printf("FSR: qcom-zc meta_tpl dibuat %ux%u (stride=%u)\n", src_w, src_h, dm.stride);
    fflush(stdout);
    return 1;
}

static EGLImageKHR import_qcom_zc(int app_fd, uint32_t offset, uint32_t stride_bytes,
                                  uint32_t src_w, uint32_t src_h, int *out_cached) {
    *out_cached = 0;
    if (offset != 0 || !ensure_qcom_meta(src_w, src_h)) return NULL;
    uint32_t stride_px = stride_bytes / 4u;
    if (stride_px != S.meta_stride_px) {
        static int warned;
        if (!warned++) {
            printf("FSR: stride beda (app=%u vs meta=%u), bypass aman\n", stride_px, S.meta_stride_px);
            fflush(stdout);
        }
        return NULL;
    }

    struct stat st;
    int can_cache = (fstat(app_fd, &st) == 0 && st.st_ino != 0);
    if (can_cache) {
        for (int i = 0; i < ZC_CACHE; i++) {
            if (S.zc[i].img && S.zc[i].dev == st.st_dev && S.zc[i].ino == st.st_ino &&
                S.zc[i].w == src_w && S.zc[i].h == src_h && S.zc[i].stride_px == stride_px) {
                S.zc[i].used = ++S.zc_tick;
                *out_cached = 1;
                return S.zc[i].img;
            }
        }
    }

    fsr_nh_t *nh = (fsr_nh_t *)malloc(S.meta_tpl_size);
    if (!nh) return NULL;
    memcpy(nh, S.meta_tpl, S.meta_tpl_size);
    int f0 = dup(app_fd);
    int f1 = dup(S.meta_fd);
    if (f0 < 0 || f1 < 0) {
        if (f0 >= 0) close(f0);
        if (f1 >= 0) close(f1);
        free(nh);
        return NULL;
    }
    int nf = nh->numFds;
    nh->data[0] = f0;
    nh->data[1] = f1;
    nh->data[nf + 9]  = 0;
    nh->data[nf + 18] = 0;
    nh->data[nf + 19] = 0;

    AHardwareBuffer_Desc d = {
        .width = src_w, .height = src_h, .layers = 1,
        .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        .usage = AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN,
        .stride = stride_px,
    };
    AHardwareBuffer *ahb = NULL;
    int rc = S.ahb_from_handle(&d, nh, 2 /* WRAP/ADOPT */, &ahb);
    free(nh);
    if (rc != 0 || !ahb) {
        close(f0);
        close(f1);
        return NULL;
    }
    const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
    EGLImageKHR img = S.create_img(S.dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, S.client_buf(ahb), ia);
    if (!img) {
        S.ahb_release(ahb);
        return NULL;
    }

    if (can_cache) {
        int victim = 0;
        for (int i = 1; i < ZC_CACHE; i++) {
            if (!S.zc[i].img || S.zc[i].used < S.zc[victim].used) victim = i;
        }
        if (S.zc[victim].img) S.destroy_img(S.dpy, S.zc[victim].img);
        if (S.zc[victim].ahb) S.ahb_release(S.zc[victim].ahb);
        S.zc[victim].dev = st.st_dev;
        S.zc[victim].ino = st.st_ino;
        S.zc[victim].w = src_w;
        S.zc[victim].h = src_h;
        S.zc[victim].stride_px = stride_px;
        S.zc[victim].ahb = ahb;
        S.zc[victim].img = img;
        S.zc[victim].used = ++S.zc_tick;
        *out_cached = 1;
        printf("FSR: qcom-zc cache slot %d (ino=%lu, %ux%u)\n", victim, (unsigned long)st.st_ino, src_w, src_h);
        fflush(stdout);
    }
    return img;
}

int fsr_pass_run(int app_fd, uint32_t offset, uint32_t stride_bytes, int rgba,
                 uint32_t src_w, uint32_t src_h, int same_frame,
                 int *out_fd, uint32_t *out_stride_bytes, uint32_t *out_w, uint32_t *out_h,
                 int *out_fence) {
    if (out_fence) *out_fence = -1;
    fsr_pass_tick_frame(!same_frame);
    if (!S.ready || app_fd < 0 || src_w < 2 || src_h < 2) return 0;
    poll_mode();
    if (S.mode == MODE_OFF) return 0;

    static int logged_fmt;
    if (!logged_fmt++) {
        printf("FSR: input fmt rgba=%d, src=%ux%u, stride=%u, off=%u (path=%s)\n",
               rgba, src_w, src_h, stride_bytes, offset, path_name(S.path));
        fflush(stdout);
    }

    if (same_frame && S.has_cached && S.mode == S.last_mode && S.sharp == S.last_sharp) {
        int dup_fd = dup(S.fd[S.last_idx]);
        if (dup_fd >= 0) {
            *out_fd = dup_fd;
            *out_stride_bytes = S.stride_bytes;
            *out_w = (uint32_t)S.out_w;
            *out_h = (uint32_t)S.out_h;
            return 1;
        }
    }

    long t0 = now_us();
    EGLImageKHR img = NULL;
    int img_cached = 0;
    float swap_rb = rgba ? 0.0f : 1.0f;

    S.active_tex(GL_TEXTURE0);
    p_glBindTexture(GL_TEXTURE_2D, S.src_tex);

    if (S.path == PATH_DMABUF) {
        EGLint attrs[] = {
            EGL_WIDTH, (EGLint)src_w,
            EGL_HEIGHT, (EGLint)src_h,
            EGL_LINUX_DRM_FOURCC_EXT, (EGLint)(rgba ? DRM_FMT_ABGR8888 : DRM_FMT_ARGB8888),
            EGL_DMA_BUF_PLANE0_FD_EXT, app_fd,
            EGL_DMA_BUF_PLANE0_OFFSET_EXT, (EGLint)offset,
            EGL_DMA_BUF_PLANE0_PITCH_EXT, (EGLint)stride_bytes,
            EGL_NONE
        };
        img = S.create_img(S.dpy, EGL_NO_CONTEXT, EGL_LINUX_DMA_BUF_EXT, NULL, attrs);
        swap_rb = 0.0f;
    } else if (S.path == PATH_QCOM_ZC) {
        img = import_qcom_zc(app_fd, offset, stride_bytes, src_w, src_h, &img_cached);
    }
    if (!img) {
        static int warned;
        if (!warned++) { printf("FSR: zero-copy import gagal (path=%s), bypass ke MDP5\n", path_name(S.path)); fflush(stdout); }
        return 0;
    }
    S.tex_img(GL_TEXTURE_2D, img);
    long imp_us = now_us() - t0;

    long td0 = now_us();
    int slot = (S.mode == MODE_ULTRA) ? 1 : 0;
    GLuint prog = slot ? S.prog_ultra : S.prog_3tap;

    if (S.slot_sync[S.idx]) {
        gpu_slot_fence_wait(S.slot_sync[S.idx]);
        S.slot_sync[S.idx] = NULL;
    }

    p_glBindFramebuffer(GL_FRAMEBUFFER, S.fbo[S.idx]);
    p_glViewport(0, 0, S.out_w, S.out_h);
    p_glDisable(GL_BLEND);
    p_glUseProgram(prog);
    p_glUniform1i(S.u_tex[slot], 0);
    p_glUniform4f(S.u_c0[slot], S.sharp, 1.0f / (float)S.out_w, 1.0f / (float)S.out_h, 0.0f);
    p_glUniform4f(S.u_c1[slot], 1.0f / (float)src_w, 1.0f / (float)src_h, swap_rb, 0.0f);
    p_glDrawArrays(GL_TRIANGLES, 0, 3);
    int nf = -1;
    if (gpu_has_native_fence()) {
        nf = gpu_native_fence_create();
        if (nf >= 0) {
            S.slot_sync[S.idx] = gpu_slot_fence_create();
        } else {
            p_glFinish();
        }
    } else {
        p_glFinish();
    }
    if (!img_cached) S.destroy_img(S.dpy, img);
    long draw_us = now_us() - td0;

    int dup_fd = dup(S.fd[S.idx]);
    if (dup_fd < 0) {
        if (nf >= 0) close(nf);
        return 0;
    }
    *out_fd = dup_fd;
    *out_stride_bytes = S.stride_bytes;
    *out_w = (uint32_t)S.out_w;
    *out_h = (uint32_t)S.out_h;
    if (out_fence) *out_fence = nf;
    else if (nf >= 0) close(nf);
    S.last_idx = S.idx;
    S.last_mode = S.mode;
    S.last_sharp = S.sharp;
    S.has_cached = 1;
    S.idx ^= 1;

    long tot = imp_us + draw_us;
    S.sum_imp += imp_us;
    S.sum_draw += draw_us;
    if (tot > S.max_us) S.max_us = tot;
    if (++S.count == 60) {
        printf("FSR(%s/%s): 60f avg imp=%ld us, draw=%ld us, tot=%ld us (max %ld us) [%ux%u -> %dx%d]\n",
               slot ? "ultra" : "3tap", path_name(S.path),
               S.sum_imp / S.count, S.sum_draw / S.count,
               (S.sum_imp + S.sum_draw) / S.count, S.max_us,
               src_w, src_h, S.out_w, S.out_h);
        fflush(stdout);
        S.sum_imp = S.sum_draw = S.max_us = S.count = 0;
    }
    return 1;
}
