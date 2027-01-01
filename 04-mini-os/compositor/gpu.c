// Driver GPU vendor tanpa Android: konteks GLES3 dan tiga buffer layar dari gralloc.
#include <android/hardware_buffer.h>
#include <android/log.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <sys/mman.h>
#include <unistd.h>
#include "common.h"
#include "gl.h"

#define DEFINE(n) __typeof__(&n) p_##n;
GL_FUNCS(DEFINE)

typedef struct {
    int version, numFds, numInts;
    int data[];
} handle_t;

#ifndef EGL_SYNC_NATIVE_FENCE_ANDROID
#define EGL_SYNC_NATIVE_FENCE_ANDROID 0x3144
#endif
#ifndef EGL_NO_NATIVE_FENCE_FD_ANDROID
#define EGL_NO_NATIVE_FENCE_FD_ANDROID (-1)
#endif

static void *egl_lib, *gl_lib, *nw_lib;
static EGLDisplay main_dpy;
static int native_fence_ok;
static PFNEGLCREATESYNCKHRPROC p_eglCreateSyncKHR;
static PFNEGLDESTROYSYNCKHRPROC p_eglDestroySyncKHR;
static PFNEGLDUPNATIVEFENCEFDANDROIDPROC p_eglDupNativeFenceFDANDROID;
static __eglMustCastToProperFunctionPointerType (*get_proc)(const char *);

void gpu_handles(void **out_dpy, void **out_egl, void **out_gl, void **out_nw) {
    *out_dpy = (void *)main_dpy;
    *out_egl = egl_lib;
    *out_gl = gl_lib;
    *out_nw = nw_lib;
}

static void *sym(void *lib, const char *name) {
    void *f = dlsym(lib, name);
    if (!f && get_proc) f = (void *)get_proc(name);
    if (!f) die(name, 0);
    return f;
}
#define EGL(name) __typeof__(&name) p_##name = (__typeof__(&name))sym(egl_lib, #name)

static void *open_driver(const char *prefix) {
    char name[64];
    const char *egl = setting("GFX_EGL", "adreno");
    if (egl[0] && strcmp(egl, "auto") != 0) {
        snprintf(name, sizeof name, "%s_%s.so", prefix, egl);
        void *lib = dlopen(name, RTLD_NOW);
        if (lib) return lib;
    }
    snprintf(name, sizeof name, "%s.so", prefix);
    void *lib = dlopen(name, RTLD_NOW);
    if (!lib) die(dlerror(), 0);
    return lib;
}

void gpu_finish(void) { p_glFinish(); }
void gpu_flush(void) { p_glFlush(); }
int gpu_has_native_fence(void) { return native_fence_ok; }

int gpu_native_fence_create(void) {
    if (!native_fence_ok) return -1;
    EGLSyncKHR sync = p_eglCreateSyncKHR(main_dpy, EGL_SYNC_NATIVE_FENCE_ANDROID, 0);
    if (sync == EGL_NO_SYNC_KHR) return -1;
    p_glFlush();
    int fd = p_eglDupNativeFenceFDANDROID(main_dpy, sync);
    p_eglDestroySyncKHR(main_dpy, sync);
    return fd >= 0 ? fd : -1;
}

void *gpu_slot_fence_create(void) {
    return (void *)p_glFenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0);
}

void gpu_slot_fence_wait(void *sync) {
    if (!sync) return;
    p_glClientWaitSync((GLsync)sync, GL_SYNC_FLUSH_COMMANDS_BIT, 1000000000ull);
    p_glDeleteSync((GLsync)sync);
}

void gpu_screenshot(int w, int h) {
    if (access("/mnt/shot", F_OK)) return;
    void *pixels = malloc((size_t)w * h * 4);
    FILE *f = fopen("/mnt/screen.raw", "wb");
    if (pixels && f) {
        p_glReadPixels(0, 0, w, h, GL_RGBA, GL_UNSIGNED_BYTE, pixels);
        fwrite(pixels, 4, (size_t)w * h, f);
        unlink("/mnt/shot");
    }
    if (f) fclose(f);
    free(pixels);
}

static int no_ahb_mode = 0;
static AHardwareBuffer *slot_ahb[BUFFERS];
static const handle_t *slot_nh[BUFFERS];
static uint8_t *readback_map[BUFFERS];

const void *gpu_slot_handle(int slot) {
    if (no_ahb_mode || slot < 0 || slot >= BUFFERS) return NULL;
    return (const void *)slot_nh[slot];
}
static size_t readback_sz = 0;
static __typeof__(&glReadPixels) p_glReadPixels_rb = NULL;
static GLuint no_ahb_fbo[BUFFERS];

void gpu_readback_slot(int slot, int w, int h) {
    if (!no_ahb_mode || slot < 0 || slot >= BUFFERS || !readback_map[slot] || !p_glReadPixels_rb) return;
    while (p_glGetError() != GL_NO_ERROR) {}
    p_glBindFramebuffer(GL_FRAMEBUFFER, 0);
    p_glPixelStorei(GL_PACK_ALIGNMENT, 4);
    p_glFinish();
    p_glReadPixels_rb(0, 0, w, h, GL_RGBA, GL_UNSIGNED_BYTE, readback_map[slot]);
    GLenum err = p_glGetError();
    static int printed = 0;
    if (!printed) {
        size_t off = ((size_t)(h / 2) * (size_t)w + (size_t)(w / 2)) * 4;
        uint8_t *p = readback_map[slot] + off;
        fprintf(stderr, "[rb] center=%02x %02x %02x %02x glerr=0x%x\n", p[0], p[1], p[2], p[3], err);
        fflush(stderr);
        printed = 1;
    }
}

int gpu_is_no_ahb(void) { return no_ahb_mode; }

void gpu_open(targets *t, int w, int h) {
#if __ANDROID_API__ >= 30
    __android_log_set_logger(__android_log_stderr_logger); // tanpa logd
#endif
    no_ahb_mode = strcmp(setting("GFX_NO_AHB", "0"), "1") == 0;
    egl_lib = open_driver("libEGL");
    gl_lib = open_driver("libGLESv2");
    nw_lib = dlopen("libnativewindow.so", RTLD_NOW);
    if (!nw_lib && !no_ahb_mode) die("libnativewindow", 0);
    get_proc = (__typeof__(get_proc))dlsym(egl_lib, "eglGetProcAddress");

    EGL(eglGetDisplay);
    EGL(eglInitialize);
    EGL(eglGetError);
    EGL(eglChooseConfig);
    EGL(eglCreateContext);
    EGL(eglCreatePbufferSurface);
    EGL(eglMakeCurrent);
    EGL(eglQueryString);

    EGLDisplay dpy = p_eglGetDisplay(EGL_DEFAULT_DISPLAY);
    main_dpy = dpy;
    if (!p_eglInitialize(dpy, 0, 0)) die("eglInitialize", p_eglGetError());
    const char *exts = p_eglQueryString(dpy, EGL_EXTENSIONS);
    printf("EGL dmabuf import: %s\n", exts && strstr(exts, "EGL_EXT_image_dma_buf_import") ? "ada" : "tidak ada");
    if (exts && strstr(exts, "EGL_ANDROID_native_fence_sync") && strstr(exts, "EGL_KHR_fence_sync")) {
        p_eglCreateSyncKHR = (PFNEGLCREATESYNCKHRPROC)dlsym(egl_lib, "eglCreateSyncKHR");
        if (!p_eglCreateSyncKHR && get_proc) p_eglCreateSyncKHR = (PFNEGLCREATESYNCKHRPROC)get_proc("eglCreateSyncKHR");
        p_eglDestroySyncKHR = (PFNEGLDESTROYSYNCKHRPROC)dlsym(egl_lib, "eglDestroySyncKHR");
        if (!p_eglDestroySyncKHR && get_proc) p_eglDestroySyncKHR = (PFNEGLDESTROYSYNCKHRPROC)get_proc("eglDestroySyncKHR");
        p_eglDupNativeFenceFDANDROID = (PFNEGLDUPNATIVEFENCEFDANDROIDPROC)dlsym(egl_lib, "eglDupNativeFenceFDANDROID");
        if (!p_eglDupNativeFenceFDANDROID && get_proc) p_eglDupNativeFenceFDANDROID = (PFNEGLDUPNATIVEFENCEFDANDROIDPROC)get_proc("eglDupNativeFenceFDANDROID");
        native_fence_ok = p_eglCreateSyncKHR && p_eglDestroySyncKHR && p_eglDupNativeFenceFDANDROID;
    }
    printf("EGL native fence: %s\n", native_fence_ok ? "ada" : "tidak ada");
    const EGLint cfg_attr[] = {EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT, EGL_SURFACE_TYPE, EGL_PBUFFER_BIT,
                               EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_NONE};
    EGLConfig cfg;
    EGLint n = 0;
    if (!p_eglChooseConfig(dpy, cfg_attr, &cfg, 1, &n) || !n) die("eglChooseConfig", p_eglGetError());
    const EGLint ctx_attr[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    EGLContext ctx = p_eglCreateContext(dpy, cfg, EGL_NO_CONTEXT, ctx_attr);
    const EGLint pb_attr[] = {EGL_WIDTH, no_ahb_mode ? w : 16, EGL_HEIGHT, no_ahb_mode ? h : 16, EGL_NONE};
    EGLSurface pb = p_eglCreatePbufferSurface(dpy, cfg, pb_attr);
    if (!ctx || !p_eglMakeCurrent(dpy, pb, pb, ctx)) die("konteks", p_eglGetError());

#define LOAD(f) p_##f = (__typeof__(&f))sym(gl_lib, #f);
    GL_FUNCS(LOAD)
    printf("GPU: %s\n", p_glGetString(GL_RENDERER));

    if (no_ahb_mode) {
        p_glReadPixels_rb = (__typeof__(&glReadPixels))sym(gl_lib, "glReadPixels");
        t->stride = (uint32_t)w;
        readback_sz = (size_t)w * (size_t)h * 4;
        for (int i = 0; i < BUFFERS; i++) {
            char p[64];
            snprintf(p, sizeof p, "/tmp/gpu_slot_%d", i);
            int fd = open(p, O_RDWR | O_CREAT | O_TRUNC | O_CLOEXEC, 0600);
            if (fd < 0 || ftruncate(fd, (off_t)readback_sz) != 0) die("tmp slot", errno);
            unlink(p);
            void *m = mmap(NULL, readback_sz, PROT_READ | PROT_WRITE, MAP_SHARED, fd, 0);
            if (m == MAP_FAILED) die("mmap tmp slot", errno);
            readback_map[i] = (uint8_t *)m;
            t->fd[i] = fd;
            t->fbo[i] = 0;
            no_ahb_fbo[i] = 0;
        }
        p_glBindFramebuffer(GL_FRAMEBUFFER, 0);
        fprintf(stderr, "[gpu] GLES3 Pbuffer ready (%dx%d x %d)\n", w, h, BUFFERS); fflush(stderr);
        return;
    }

    __typeof__(&AHardwareBuffer_allocate) alloc = sym(nw_lib, "AHardwareBuffer_allocate");
    __typeof__(&AHardwareBuffer_describe) describe = sym(nw_lib, "AHardwareBuffer_describe");
    const handle_t *(*get_handle)(const AHardwareBuffer *) = sym(nw_lib, "AHardwareBuffer_getNativeHandle");
    // Konversi ke ANativeWindowBuffer ada di loader libEGL sistem (/system/lib64/libEGL.so).
    void *loader = dlopen("/system/lib64/libEGL.so", RTLD_NOW);
    if (!loader) die("dlopen libEGL sistem", 0);
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC client_buffer = sym(loader, "eglGetNativeClientBufferANDROID");
    PFNEGLCREATEIMAGEKHRPROC create_image = (PFNEGLCREATEIMAGEKHRPROC)sym(egl_lib, "eglCreateImageKHR");
    PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC image_storage =
        (PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC)sym(gl_lib, "glEGLImageTargetRenderbufferStorageOES");

    for (int i = 0; i < BUFFERS; i++) {
        AHardwareBuffer_Desc d = {.width = w,
                                  .height = h,
                                  .layers = 1,
                                  .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
                                  .usage = AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT |
                                           AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE |
                                           AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN |
                                           AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY};
        AHardwareBuffer *buf = NULL;
        int rc = alloc(&d, &buf);
        if (rc) die("AHardwareBuffer_allocate", rc);
        describe(buf, &d);
        t->stride = d.stride;
        const handle_t *hnd = get_handle(buf);
        slot_ahb[i] = buf;
        slot_nh[i] = hnd;
        t->fd[i] = hnd->data[0];
        if (hnd->numFds > 1) {
            size_t need = (size_t)d.stride * (size_t)h * 4;
            for (int k = 0; k < hnd->numFds; k++) {
                void *probe = mmap(NULL, need, PROT_READ, MAP_SHARED, hnd->data[k], 0);
                if (probe != MAP_FAILED) {
                    munmap(probe, need);
                    t->fd[i] = hnd->data[k];
                    break;
                }
            }
        }

        const EGLint img_attr[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
        EGLImageKHR img = create_image(dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, client_buffer(buf), img_attr);
        if (!img) die("eglCreateImageKHR", p_eglGetError());
        GLuint rb;
        p_glGenRenderbuffers(1, &rb);
        p_glBindRenderbuffer(GL_RENDERBUFFER, rb);
        image_storage(GL_RENDERBUFFER, img);
        GLenum err = p_glGetError();
        if (err) die("renderbuffer dari EGLImage", err);
        p_glGenFramebuffers(1, &t->fbo[i]);
        p_glBindFramebuffer(GL_FRAMEBUFFER, t->fbo[i]);
        p_glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb);
        GLenum status = p_glCheckFramebufferStatus(GL_FRAMEBUFFER);
        if (status != GL_FRAMEBUFFER_COMPLETE) die("framebuffer tidak lengkap", status);
    }
}
