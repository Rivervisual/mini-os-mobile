// Live split-screen demo di layar fisik Redmi 3S (MDP5 720x1280 portrait):
// Kiri garis pemisah: Bilinear biasa | Kanan garis pemisah: FastCAS 1-pass FP16 (0 MB extra RAM).
// Otomatis berjalan selama N detik (bawaan 20s) lalu keluar bersih.
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES3/gl3.h>
#include <GLES2/gl2ext.h>
#include <android/hardware_buffer.h>
#include <android/log.h>
#include <dlfcn.h>
#include <fcntl.h>
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <time.h>
#include <unistd.h>

#define PANEL_W 720
#define PANEL_H 1280
#define IN_W 360
#define IN_H 640
#define ATOMIC_COMMIT 0xC0085380u
#define FORMAT_RGBA 13
#define BUFFERS 2

typedef struct { int version, numFds, numInts; int data[]; } native_handle_t;
static void put32(uint8_t *b, int off, uint32_t v) { memcpy(b + off, &v, 4); }

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

static int mdp_commit_layer(int fb, uint32_t pipe, int fd, uint32_t stride_px) {
    uint8_t l[192] = {0};
    put32(l, 4, pipe);
    l[10] = 0xFF;
    l[12] = 0;
    put32(l, 16, 0xFFFFFFFF);
    put32(l, 24, 1);
    uint32_t r[4] = {0, 0, PANEL_W, PANEL_H};
    for (int i = 0; i < 4; i++) {
        put32(l, 32 + 4 * i, r[i]);
        put32(l, 48 + 4 * i, r[i]);
    }
    uint32_t pitch = stride_px * 4;
    put32(l, 72, pitch / 4);
    put32(l, 76, PANEL_H);
    put32(l, 80, FORMAT_RGBA);
    put32(l, 84, (uint32_t)fd);
    put32(l, 92, pitch);
    put32(l, 132, 1);
    put32(l, 136, 1);
    put32(l, 140, 1);
    put32(l, 144, 0xFFFFFFFF);

    uint8_t c[112] = {0};
    put32(c, 0, 0x00010000);
    put32(c, 8, 0x02);
    put32(c, 12, 0xFFFFFFFF);
    put32(c, 72, 0xFFFFFFFF);
    uint64_t ptr = (uint64_t)(uintptr_t)l;
    memcpy(c + 48, &ptr, 8);
    put32(c, 56, 1);
    if (ioctl(fb, (int)ATOMIC_COMMIT, c) < 0) return -1;
    for (int off = 12; off <= 72; off += 60) {
        int fence;
        memcpy(&fence, c + off, 4);
        if (fence >= 0) close(fence);
    }
    return 0;
}

static const char *VS_SRC =
    "#version 300 es\n"
    "void main() {\n"
    "  vec2 p = vec2((gl_VertexID==1)?3.0:-1.0, (gl_VertexID==2)?3.0:-1.0);\n"
    "  gl_Position = vec4(p, 0.0, 1.0);\n"
    "}\n";

// Split-screen shader: kiri = Bilinear, kanan = FastCAS 1-pass FP16 (sharp=0.95 agar jelas di mata).
static const char *FS_SPLIT_SRC =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uTex;\n"
    "uniform highp vec4 uParams;\n" // (invOutW, invOutH, invInW, invInH)
    "uniform highp float uSplitX;\n"
    "out mediump vec4 oColor;\n"
    "void main() {\n"
    "  highp vec2 uv = gl_FragCoord.xy * uParams.xy;\n"
    "  // Garis pemisah putih tegas\n"
    "  if (abs(uv.x - uSplitX) < 0.004) { oColor = vec4(1.0, 0.92, 0.25, 1.0); return; }\n"
    "  mediump vec3 e = texture(uTex, uv).rgb;\n"
    "  if (uv.x < uSplitX) {\n"
    "    oColor = vec4(e, 1.0);\n"
    "    return;\n"
    "  }\n"
    "  highp vec2 off = uParams.zw * 0.75;\n"
    "  mediump vec3 b = texture(uTex, uv + vec2(0.0, -off.y)).rgb;\n"
    "  mediump vec3 d = texture(uTex, uv + vec2(-off.x, 0.0)).rgb;\n"
    "  mediump vec3 f = texture(uTex, uv + vec2(off.x, 0.0)).rgb;\n"
    "  mediump vec3 h = texture(uTex, uv + vec2(0.0, off.y)).rgb;\n"
    "  mediump vec3 mn = min(min(b, d), min(f, min(h, e)));\n"
    "  mediump vec3 mx = max(max(b, d), max(f, max(h, e)));\n"
    "  mediump float amp = sqrt(clamp(min(mn.g, 1.0 - mx.g) / max(mx.g, 0.001), 0.0, 1.0));\n"
    "  mediump float w = amp * -0.22;\n"
    "  mediump vec3 res = (e + w * (b + d + f + h)) / (1.0 + 4.0 * w);\n"
    "  oColor = vec4(clamp(res, mn, mx), 1.0);\n"
    "}\n";

static uint8_t *make_scene(void) {
    uint8_t *px = (uint8_t *)malloc((size_t)IN_W * IN_H * 4);
    if (!px) return NULL;
    for (int y = 0; y < IN_H; y++) {
        for (int x = 0; x < IN_W; x++) {
            float fx = (float)x / IN_W;
            float fy = (float)y / IN_H;
            int r, g, b;
            // Langit + matahari + bukit + tanah bertekstur + kisi pagar + crosshair tajam
            if (fy > 0.50f) {
                // Langit (ingat OpenGL Y=0 di bawah)
                float t = (fy - 0.50f) * 2.0f;
                r = (int)(160 - 120 * t);
                g = (int)(195 - 105 * t);
                b = (int)(240 - 60 * t);
                // Bukit diagonal
                float m1 = 0.50f + 0.14f * (1.0f - fabsf(fx - 0.25f) * 3.2f);
                float m2 = 0.50f + 0.18f * (1.0f - fabsf(fx - 0.72f) * 2.8f);
                if (fy < m1) { r = 64; g = 78; b = 92; }
                if (fy < m2) { r = 46; g = 58; b = 70; }
            } else {
                // Tanah rumput bertekstur halus + jalan diagonal
                int grain = ((x * 37 + y * 17) ^ (x * 13)) & 15;
                r = 68 + grain;
                g = 98 + grain * 2;
                b = 52 + grain / 2;
                // Jalan perspektif
                float road_half = 0.04f + (0.50f - fy) * 0.62f;
                if (fabsf(fx - 0.5f) < road_half) {
                    r = 62; g = 65; b = 70;
                    if (fabsf(fx - 0.5f) < 0.009f && ((y / 14) & 1)) {
                        r = 240; g = 212; b = 72;
                    }
                }
            }
            // Pagar kisi tajam di tengah (paling gampang dilihat bedanya Bilinear vs FastCAS!)
            if (fy > 0.30f && fy < 0.72f) {
                int grid = (x % 12 == 0) || (y % 12 == 0);
                int diag = ((x + y) % 24 == 0) || ((x - y + 1024) % 24 == 0);
                if (grid) { r = 230; g = 236; b = 240; }
                else if (diag) { r = 26; g = 30; b = 36; }
            }
            // Crosshair merah/putih tengah layar
            int dx = abs(x - IN_W / 2), dy = abs(y - IN_H / 2);
            if ((dx < 2 && dy > 4 && dy < 22) || (dy < 2 && dx > 4 && dx < 22)) {
                r = 250; g = 255; b = 248;
            }
            if (dx <= 2 && dy <= 2) { r = 255; g = 55; b = 55; }

            // Banner atas & bawah agar tahu kiri=Bilinear, kanan=FastCAS (pola garis kontras)
            if (fy > 0.88f && fy < 0.94f) {
                r = (fx < 0.5f) ? 200 : 40;
                g = (fx < 0.5f) ? 80 : 185;
                b = (fx < 0.5f) ? 70 : 120;
            }

            size_t idx = ((size_t)y * IN_W + (size_t)x) * 4u;
            px[idx + 0] = (uint8_t)r;
            px[idx + 1] = (uint8_t)g;
            px[idx + 2] = (uint8_t)b;
            px[idx + 3] = 255;
        }
    }
    return px;
}

int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    __android_log_set_logger(__android_log_stderr_logger);
    int secs = (argc > 1) ? atoi(argv[1]) : 20;

    void *egl_lib = dlopen("libEGL_adreno.so", RTLD_NOW);
    void *gl_lib  = dlopen("libGLESv2_adreno.so", RTLD_NOW);
    void *nw_lib  = dlopen("libnativewindow.so", RTLD_NOW);
    void *loader  = dlopen("/system/lib64/libEGL.so", RTLD_NOW);
    if (!egl_lib || !gl_lib || !nw_lib || !loader) {
        fprintf(stderr, "dlopen gagal: %s\n", dlerror());
        return 1;
    }

    __typeof__(&eglGetDisplay) p_eglGetDisplay = dlsym(egl_lib, "eglGetDisplay");
    __typeof__(&eglInitialize) p_eglInitialize = dlsym(egl_lib, "eglInitialize");
    __typeof__(&eglChooseConfig) p_eglChooseConfig = dlsym(egl_lib, "eglChooseConfig");
    __typeof__(&eglCreateContext) p_eglCreateContext = dlsym(egl_lib, "eglCreateContext");
    __typeof__(&eglCreatePbufferSurface) p_eglCreatePbufferSurface = dlsym(egl_lib, "eglCreatePbufferSurface");
    __typeof__(&eglMakeCurrent) p_eglMakeCurrent = dlsym(egl_lib, "eglMakeCurrent");
    __typeof__(&eglGetProcAddress) p_eglGetProcAddress = dlsym(egl_lib, "eglGetProcAddress");

    EGLDisplay dpy = p_eglGetDisplay(EGL_DEFAULT_DISPLAY);
    p_eglInitialize(dpy, NULL, NULL);
    const EGLint ca[] = {EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT, EGL_SURFACE_TYPE, EGL_PBUFFER_BIT,
                         EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_NONE};
    EGLConfig cfg; EGLint n = 0;
    p_eglChooseConfig(dpy, ca, &cfg, 1, &n);
    const EGLint xa[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    const EGLint pa[] = {EGL_WIDTH, 16, EGL_HEIGHT, 16, EGL_NONE};
    EGLContext ctx = p_eglCreateContext(dpy, cfg, EGL_NO_CONTEXT, xa);
    EGLSurface pb  = p_eglCreatePbufferSurface(dpy, cfg, pa);
    p_eglMakeCurrent(dpy, pb, pb, ctx);

#define GL(f) __typeof__(&f) p_##f = dlsym(gl_lib, #f); if (!p_##f) p_##f = (__typeof__(&f))p_eglGetProcAddress(#f)
    GL(glCreateShader); GL(glShaderSource); GL(glCompileShader);
    GL(glCreateProgram); GL(glAttachShader); GL(glLinkProgram);
    GL(glUseProgram); GL(glGetUniformLocation); GL(glUniform1i); GL(glUniform1f); GL(glUniform4f);
    GL(glGenTextures); GL(glBindTexture); GL(glTexImage2D); GL(glTexParameteri);
    GL(glGenRenderbuffers); GL(glBindRenderbuffer); GL(glGenFramebuffers); GL(glBindFramebuffer);
    GL(glFramebufferRenderbuffer); GL(glViewport); GL(glDrawArrays); GL(glFinish);
    PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC p_glEGLImageTargetRenderbufferStorageOES =
        (PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC)dlsym(gl_lib, "glEGLImageTargetRenderbufferStorageOES");

    __typeof__(&AHardwareBuffer_allocate) p_alloc = dlsym(nw_lib, "AHardwareBuffer_allocate");
    __typeof__(&AHardwareBuffer_describe) p_desc = dlsym(nw_lib, "AHardwareBuffer_describe");
    const native_handle_t *(*p_handle)(const AHardwareBuffer *) = dlsym(nw_lib, "AHardwareBuffer_getNativeHandle");
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC p_cb = dlsym(loader, "eglGetNativeClientBufferANDROID");
    PFNEGLCREATEIMAGEKHRPROC p_img = (PFNEGLCREATEIMAGEKHRPROC)dlsym(egl_lib, "eglCreateImageKHR");

    GLuint fbo[BUFFERS]; int fd[BUFFERS]; uint32_t stride_px = PANEL_W;
    for (int i = 0; i < BUFFERS; i++) {
        AHardwareBuffer_Desc d = {
            .width = PANEL_W, .height = PANEL_H, .layers = 1,
            .format = AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
            .usage = AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT | AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE |
                     AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN | AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY,
        };
        AHardwareBuffer *buf = NULL;
        if (p_alloc(&d, &buf) != 0) { fprintf(stderr, "AHB alloc gagal\n"); return 1; }
        p_desc(buf, &d);
        stride_px = d.stride;
        fd[i] = p_handle(buf)->data[0];
        const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
        EGLImageKHR img = p_img(dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, p_cb(buf), ia);
        GLuint rb;
        p_glGenRenderbuffers(1, &rb);
        p_glBindRenderbuffer(GL_RENDERBUFFER, rb);
        p_glEGLImageTargetRenderbufferStorageOES(GL_RENDERBUFFER, img);
        p_glGenFramebuffers(1, &fbo[i]);
        p_glBindFramebuffer(GL_FRAMEBUFFER, fbo[i]);
        p_glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb);
    }

    uint8_t *scene = make_scene();
    GLuint tex = 0;
    p_glGenTextures(1, &tex);
    p_glBindTexture(GL_TEXTURE_2D, tex);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, IN_W, IN_H, 0, GL_RGBA, GL_UNSIGNED_BYTE, scene);
    free(scene);

    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    p_glShaderSource(vs, 1, &VS_SRC, NULL); p_glCompileShader(vs);
    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER);
    p_glShaderSource(fs, 1, &FS_SPLIT_SRC, NULL); p_glCompileShader(fs);
    GLuint prog = p_glCreateProgram();
    p_glAttachShader(prog, vs); p_glAttachShader(prog, fs); p_glLinkProgram(prog);
    p_glUseProgram(prog);
    p_glUniform1i(p_glGetUniformLocation(prog, "uTex"), 0);
    p_glUniform4f(p_glGetUniformLocation(prog, "uParams"),
                  1.0f / PANEL_W, 1.0f / PANEL_H, 1.0f / IN_W, 1.0f / IN_H);
    int u_split = p_glGetUniformLocation(prog, "uSplitX");

    int fb = open("/dev/fb0", O_RDWR);
    if (fb < 0) { fprintf(stderr, "gagal buka /dev/fb0\n"); return 1; }

    printf("LIVE DEMO: kiri=Bilinear, kanan=FastCAS 1p FP16 (%dx%d -> %dx%d) selama %ds\n",
           IN_W, IN_H, PANEL_W, PANEL_H, secs);
    double t_start = now_ms();
    int frames = 0, idx = 0;
    while ((now_ms() - t_start) < (double)secs * 1000.0) {
        double sec = (now_ms() - t_start) / 1000.0;
        float split = 0.5f + 0.35f * sinf((float)sec * 1.1f);
        p_glBindFramebuffer(GL_FRAMEBUFFER, fbo[idx]);
        p_glViewport(0, 0, PANEL_W, PANEL_H);
        p_glUniform1f(u_split, split);
        p_glDrawArrays(GL_TRIANGLES, 0, 3);
        p_glFinish();
        if (mdp_commit_layer(fb, 16, fd[idx], stride_px) != 0) {
            fprintf(stderr, "mdp_commit_layer gagal\n");
            break;
        }
        idx ^= 1;
        frames++;
    }
    double elapsed = (now_ms() - t_start) / 1000.0;
    printf("SELESAI: %d frame dalam %.2fs (%.1f FPS)\n", frames, elapsed, frames / elapsed);
    close(fb);
    return 0;
}
