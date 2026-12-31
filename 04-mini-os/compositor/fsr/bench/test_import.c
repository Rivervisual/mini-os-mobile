// Probe presisi: uji apakah meta_tpl 64x64 + fd[0] 720x1148 (stride=768)
// menghasilkan stride/warna yang benar atau garis-garis obrak-abrik!
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES3/gl3.h>
#include <GLES2/gl2ext.h>
#include <android/hardware_buffer.h>
#include <android/log.h>
#include <dlfcn.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>

typedef struct { int version, numFds, numInts; int data[]; } nh_t;

static const char *VS =
    "#version 300 es\n"
    "void main(){vec2 p=vec2((gl_VertexID==1)?3.0:-1.0,(gl_VertexID==2)?3.0:-1.0);gl_Position=vec4(p,0.,1.);}\n";
static const char *FS =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uTex;\n"
    "out mediump vec4 oColor;\n"
    "void main(){ oColor = texture(uTex, gl_FragCoord.xy / vec2(720.0, 1148.0)); }\n";

int main(void) {
    setvbuf(stdout, NULL, _IONBF, 0);
    __android_log_set_logger(__android_log_stderr_logger);
    void *el = dlopen("libEGL_adreno.so", RTLD_NOW);
    void *gl = dlopen("libGLESv2_adreno.so", RTLD_NOW);
    void *nw = dlopen("libnativewindow.so", RTLD_NOW);
    void *ld = dlopen("/system/lib64/libEGL.so", RTLD_NOW);

    __typeof__(&eglGetDisplay) p_gd = dlsym(el, "eglGetDisplay");
    __typeof__(&eglInitialize) p_ei = dlsym(el, "eglInitialize");
    __typeof__(&eglChooseConfig) p_cc = dlsym(el, "eglChooseConfig");
    __typeof__(&eglCreateContext) p_cx = dlsym(el, "eglCreateContext");
    __typeof__(&eglCreatePbufferSurface) p_pb = dlsym(el, "eglCreatePbufferSurface");
    __typeof__(&eglMakeCurrent) p_mc = dlsym(el, "eglMakeCurrent");
    __typeof__(&eglGetProcAddress) p_gp = dlsym(el, "eglGetProcAddress");
    EGLDisplay dpy = p_gd(EGL_DEFAULT_DISPLAY);
    p_ei(dpy, NULL, NULL);
    const EGLint ca[] = {EGL_RENDERABLE_TYPE, EGL_OPENGL_ES3_BIT, EGL_SURFACE_TYPE, EGL_PBUFFER_BIT,
                         EGL_RED_SIZE, 8, EGL_GREEN_SIZE, 8, EGL_BLUE_SIZE, 8, EGL_ALPHA_SIZE, 8, EGL_NONE};
    EGLConfig cfg; EGLint n = 0; p_cc(dpy, ca, &cfg, 1, &n);
    const EGLint xa[] = {EGL_CONTEXT_CLIENT_VERSION, 3, EGL_NONE};
    const EGLint pa[] = {EGL_WIDTH, 16, EGL_HEIGHT, 16, EGL_NONE};
    p_mc(dpy, p_pb(dpy, cfg, pa), p_pb(dpy, cfg, pa), p_cx(dpy, cfg, EGL_NO_CONTEXT, xa));

#define G(f) __typeof__(&f) p_##f = dlsym(gl, #f); if(!p_##f) p_##f = (__typeof__(&f))p_gp(#f)
    G(glCreateShader); G(glShaderSource); G(glCompileShader);
    G(glCreateProgram); G(glAttachShader); G(glLinkProgram); G(glUseProgram);
    G(glGenTextures); G(glBindTexture); G(glTexImage2D); G(glTexParameteri);
    G(glGenFramebuffers); G(glBindFramebuffer); G(glFramebufferTexture2D);
    G(glViewport); G(glDrawArrays); G(glFinish); G(glReadPixels);
    PFNGLEGLIMAGETARGETTEXTURE2DOESPROC p_teximg = dlsym(gl, "glEGLImageTargetTexture2DOES");

    __typeof__(&AHardwareBuffer_allocate) alloc = dlsym(nw, "AHardwareBuffer_allocate");
    __typeof__(&AHardwareBuffer_describe) desc = dlsym(nw, "AHardwareBuffer_describe");
    int (*from_h)(const AHardwareBuffer_Desc *, const nh_t *, int32_t, AHardwareBuffer **) = dlsym(nw, "AHardwareBuffer_createFromHandle");
    const nh_t *(*get_nh)(const AHardwareBuffer *) = dlsym(nw, "AHardwareBuffer_getNativeHandle");
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC pcb = dlsym(ld, "eglGetNativeClientBufferANDROID");
    PFNEGLCREATEIMAGEKHRPROC pimg = (PFNEGLCREATEIMAGEKHRPROC)dlsym(el, "eglCreateImageKHR");

    const uint32_t W = 720, H = 1148;
    // Compare flags: A (linear, CPU_READ_OFTEN) vs B (SurfaceFlinger-like, GPU only!)
    AHardwareBuffer_Desc dA = {W, H, 1, AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT | AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN | AHARDWAREBUFFER_USAGE_CPU_WRITE_OFTEN, 0,0,0};
    AHardwareBuffer *bA = NULL; alloc(&dA, &bA); desc(bA, &dA);
    const nh_t *nhA = get_nh(bA);

    AHardwareBuffer_Desc dS = {W, H, 1, AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT | AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY, 0,0,0};
    AHardwareBuffer *bS = NULL; alloc(&dS, &bS); desc(bS, &dS);
    const nh_t *nhS = get_nh(bS);

    printf("LINEAR  (CPU_READ): stride=%u flags=0x%x int11=0x%x size=0x%x\n", dA.stride, nhA->data[nhA->numFds+1], nhA->data[nhA->numFds+11], nhA->data[nhA->numFds+13]);
    printf("GPUONLY (OVERLAY ): stride=%u flags=0x%x int11=0x%x size=0x%x\n", dS.stride, nhS->data[nhS->numFds+1], nhS->data[nhS->numFds+11], nhS->data[nhS->numFds+13]);

    // Isi bA dengan 4 kuadran warna tegas:
    // y<H/2, x<W/2 = RED(255,0,0) | y<H/2, x>=W/2 = GREEN(0,255,0)
    // y>=H/2, x<W/2 = BLUE(0,0,255) | y>=H/2, x>=W/2 = WHITE(255,255,255)
    size_t sz = (size_t)dA.stride * 4u * H;
    uint8_t *m = mmap(NULL, sz, PROT_READ | PROT_WRITE, MAP_SHARED, nhA->data[0], 0);
    for (uint32_t y = 0; y < H; y++) {
        for (uint32_t x = 0; x < W; x++) {
            uint8_t *p = m + ((size_t)y * dA.stride + x) * 4u;
            if (y < H/2 && x < W/2) { p[0]=255; p[1]=0;   p[2]=0;   p[3]=255; }
            else if (y < H/2)       { p[0]=0;   p[1]=255; p[2]=0;   p[3]=255; }
            else if (x < W/2)       { p[0]=0;   p[1]=0;   p[2]=255; p[3]=255; }
            else                    { p[0]=255; p[1]=255; p[2]=255; p[3]=255; }
        }
    }
    munmap(m, sz);

    // FIX: Allocate meta_tpl at the EXACT matching (W, H) = (720, 1148) (cached once per resolution)!
    AHardwareBuffer_Desc dm = {W, H, 1, AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN, 0,0,0};
    AHardwareBuffer *bm = NULL; alloc(&dm, &bm); desc(bm, &dm);
    const nh_t *nhm = get_nh(bm);
    size_t hsz = sizeof(nh_t) + (size_t)(nhm->numFds + nhm->numInts) * sizeof(int);
    nh_t *nh = malloc(hsz); memcpy(nh, nhm, hsz);
    int nf = nh->numFds;
    nh->data[0] = dup(nhA->data[0]);
    nh->data[1] = dup(nhm->data[1]);
    nh->data[nf+9] = 0;
    nh->data[nf+18] = 0;
    nh->data[nf+19] = 0;

    printf("MATCH   (%ux%u): stride=%u flags=0x%x int11=0x%x size=0x%x\n", dm.width, dm.height, dm.stride, nhm->data[nf+1], nhm->data[nf+11], nhm->data[nf+13]);

    AHardwareBuffer_Desc dWrap = {W, H, 1, AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
        AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE | AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN, dA.stride,0,0};
    AHardwareBuffer *bw = NULL;
    int rc = from_h(&dWrap, nh, 2, &bw);
    const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
    EGLImageKHR img = pimg(dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, pcb(bw), ia);

    GLuint dst_tex, fbo, stex;
    p_glGenTextures(1, &dst_tex); p_glBindTexture(GL_TEXTURE_2D, dst_tex);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, W, H, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
    p_glGenFramebuffers(1, &fbo); p_glBindFramebuffer(GL_FRAMEBUFFER, fbo);
    p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, dst_tex, 0);

    p_glGenTextures(1, &stex); p_glBindTexture(GL_TEXTURE_2D, stex);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_teximg(GL_TEXTURE_2D, img);

    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER); p_glShaderSource(vs, 1, &VS, NULL); p_glCompileShader(vs);
    GLuint fs = p_glCreateShader(GL_FRAGMENT_SHADER); p_glShaderSource(fs, 1, &FS, NULL); p_glCompileShader(fs);
    GLuint prog = p_glCreateProgram(); p_glAttachShader(prog, vs); p_glAttachShader(prog, fs); p_glLinkProgram(prog);
    p_glUseProgram(prog);
    p_glViewport(0, 0, W, H);
    p_glDrawArrays(GL_TRIANGLES, 0, 3);
    p_glFinish();

    int pts[4][2] = {{100, 100}, {600, 100}, {100, 900}, {600, 900}};
    const char *exp[4] = {"RED(255,0,0)", "GRN(0,255,0)", "BLU(0,0,255)", "WHT(255,255,255)"};
    printf("rc=%d img=%p\n", rc, img);
    for (int i = 0; i < 4; i++) {
        uint8_t px[4] = {0};
        p_glReadPixels(pts[i][0], pts[i][1], 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, px);
        printf("  (%3d,%3d) got=(%3u,%3u,%3u,%3u)  exp=%s\n", pts[i][0], pts[i][1], px[0], px[1], px[2], px[3], exp[i]);
    }
    return 0;
}
