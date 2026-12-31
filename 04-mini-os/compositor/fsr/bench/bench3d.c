// Real 3D OpenGL ES 3.0 pixel-shader benchmark di Adreno 505 (tanpa internet).
// Mengukur FPS nyata: Native 720x1280 (FSR OFF) vs Render Scale + FastCAS 3tap (FSR ON).
// Jika argumen ke-2 = "show", tampilkan live di layar /dev/fb0 selama 5 detik per mode!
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
#define ATOMIC_COMMIT 0xC0085380u
#define FORMAT_RGBA 13

typedef struct { int version, numFds, numInts; int data[]; } nh_t;
static void put32(uint8_t *b, int off, uint32_t v) { memcpy(b + off, &v, 4); }

static double now_ms(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (double)ts.tv_sec * 1000.0 + (double)ts.tv_nsec / 1e6;
}

static int mdp_commit(int fb, int fd, uint32_t stride_px) {
    uint8_t l[192] = {0};
    put32(l, 4, 1); l[10] = 0xFF; l[12] = 2; put32(l, 16, 0xFFFFFFFF); put32(l, 24, 1);
    uint32_t r[4] = {0, 0, PANEL_W, PANEL_H};
    for (int i = 0; i < 4; i++) { put32(l, 32 + 4 * i, r[i]); put32(l, 48 + 4 * i, r[i]); }
    uint32_t pitch = stride_px * 4;
    put32(l, 72, pitch / 4); put32(l, 76, PANEL_H); put32(l, 80, FORMAT_RGBA);
    put32(l, 84, (uint32_t)fd); put32(l, 92, pitch);
    put32(l, 132, 1); put32(l, 136, 1); put32(l, 140, 1); put32(l, 144, 0xFFFFFFFF);
    uint8_t c[112] = {0};
    put32(c, 0, 0x00010000); put32(c, 8, 0x02); put32(c, 12, 0xFFFFFFFF); put32(c, 72, 0xFFFFFFFF);
    uint64_t ptr = (uint64_t)(uintptr_t)l; memcpy(c + 48, &ptr, 8); put32(c, 56, 1);
    if (ioctl(fb, (int)ATOMIC_COMMIT, c) < 0) return -1;
    for (int off = 12; off <= 72; off += 60) { int f; memcpy(&f, c + off, 4); if (f >= 0) close(f); }
    return 0;
}

static const char *VS =
    "#version 300 es\n"
    "void main(){vec2 p=vec2((gl_VertexID==1)?3.0:-1.0,(gl_VertexID==2)?3.0:-1.0);gl_Position=vec4(p,0.,1.);}\n";

// Heavy-ish 3D raymarched landscape + grid + fog + lighting (mensimulasikan beban pixel shader game 3D seperti PUBG).
static const char *FS_3D =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform highp vec4 uResTime;\n" // (w, h, invW, invH)
    "uniform highp float uTime;\n"
    "out mediump vec4 oColor;\n"
    "float terrain(vec2 p){\n"
    "  return 0.55*sin(p.x*0.65)*cos(p.y*0.55) + 0.25*sin(p.x*1.7+p.y*1.2) + 0.12*cos(p.y*2.9-p.x*2.1);\n"
    "}\n"
    "void main(){\n"
    "  vec2 uv = (gl_FragCoord.xy * uResTime.zw - 0.5) * vec2(uResTime.x/uResTime.y, 1.0);\n"
    "  vec3 ro = vec3(sin(uTime*0.35)*1.4, 2.2, uTime*1.8);\n"
    "  vec3 rd = normalize(vec3(uv.x, uv.y - 0.28, 1.15));\n"
    "  float t = 0.5; float hit = 0.0;\n"
    "  for(int i=0;i<24;i++){\n"
    "    vec3 p = ro + rd * t;\n"
    "    float h = terrain(p.xz);\n"
    "    if(p.y < h){ hit = 1.0; break; }\n"
    "    t += max(0.18, (p.y - h) * 0.48);\n"
    "    if(t > 24.0) break;\n"
    "  }\n"
    "  vec3 sky = mix(vec3(0.62,0.78,0.95), vec3(0.14,0.30,0.62), clamp(uv.y+0.3,0.0,1.0));\n"
    "  if(hit < 0.5){ oColor = vec4(sky, 1.0); return; }\n"
    "  vec3 p = ro + rd * t;\n"
    "  float e = 0.08;\n"
    "  vec3 n = normalize(vec3(terrain(p.xz-vec2(e,0.))-terrain(p.xz+vec2(e,0.)), 2.*e, terrain(p.xz-vec2(0.,e))-terrain(p.xz+vec2(0.,e))));\n"
    "  float diff = max(dot(n, normalize(vec3(0.6,0.8,-0.4))), 0.0);\n"
    "  float grid = step(0.90, fract(p.x*1.5)) + step(0.90, fract(p.z*1.5));\n"
    "  vec3 base = mix(vec3(0.24,0.44,0.20), vec3(0.58,0.52,0.38), clamp(p.y*1.2+0.4,0.0,1.0));\n"
    "  base = mix(base, vec3(0.85,0.88,0.82), clamp(grid*0.45,0.0,0.45));\n"
    "  vec3 col = base * (0.28 + 0.85 * diff);\n"
    "  float fog = 1.0 - exp(-t * 0.095);\n"
    "  oColor = vec4(mix(col, sky, fog), 1.0);\n"
    "}\n";

static const char *FS_CAS3 =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uTex;\n"
    "uniform highp vec4 uCon0;\n"
    "uniform highp vec4 uCon1;\n"
    "out mediump vec4 oColor;\n"
    "void main(){\n"
    "  highp vec2 uv = gl_FragCoord.xy * uCon0.yz;\n"
    "  highp vec2 od = uCon1.xy * 0.70;\n"
    "  mediump vec3 e = texture(uTex, uv).rgb;\n"
    "  mediump vec3 a = texture(uTex, uv - od).rgb;\n"
    "  mediump vec3 c = texture(uTex, uv + od).rgb;\n"
    "  mediump vec3 mn = min(min(a, c), e);\n"
    "  mediump vec3 mx = max(max(a, c), e);\n"
    "  mediump float k = 0.45 + 0.85 * uCon0.x;\n"
    "  oColor = vec4(clamp(e + (e - (a + c) * 0.5) * k, mn, mx), 1.0);\n"
    "}\n";

static const char *FS_BIL =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform sampler2D uTex;\n"
    "uniform highp vec4 uCon0;\n"
    "out mediump vec4 oColor;\n"
    "void main(){ oColor = texture(uTex, gl_FragCoord.xy * uCon0.yz); }\n";

int main(int argc, char **argv) {
    setvbuf(stdout, NULL, _IONBF, 0);
    __android_log_set_logger(__android_log_stderr_logger);
    int show = (argc > 1 && strcmp(argv[1], "show") == 0);

    void *el = dlopen("libEGL_adreno.so", RTLD_NOW);
    void *gl = dlopen("libGLESv2_adreno.so", RTLD_NOW);
    void *nw = dlopen("libnativewindow.so", RTLD_NOW);
    void *ld = dlopen("/system/lib64/libEGL.so", RTLD_NOW);
    if (!el || !gl || !nw || !ld) { fprintf(stderr, "dlopen failed\n"); return 1; }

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
    G(glCreateProgram); G(glAttachShader); G(glLinkProgram);
    G(glUseProgram); G(glGetUniformLocation); G(glUniform1i); G(glUniform1f); G(glUniform4f);
    G(glGenTextures); G(glBindTexture); G(glTexImage2D); G(glTexParameteri); G(glDeleteTextures);
    G(glGenRenderbuffers); G(glBindRenderbuffer); G(glGenFramebuffers); G(glBindFramebuffer);
    G(glFramebufferRenderbuffer); G(glFramebufferTexture2D); G(glDeleteFramebuffers);
    G(glViewport); G(glDrawArrays); G(glFinish); G(glGetString);
    PFNGLEGLIMAGETARGETRENDERBUFFERSTORAGEOESPROC p_rbimg = dlsym(gl, "glEGLImageTargetRenderbufferStorageOES");

    GLuint vs = p_glCreateShader(GL_VERTEX_SHADER);
    p_glShaderSource(vs, 1, &VS, NULL); p_glCompileShader(vs);

    GLuint fs3d = p_glCreateShader(GL_FRAGMENT_SHADER); p_glShaderSource(fs3d, 1, &FS_3D, NULL); p_glCompileShader(fs3d);
    GLuint p3d = p_glCreateProgram(); p_glAttachShader(p3d, vs); p_glAttachShader(p3d, fs3d); p_glLinkProgram(p3d);
    int u_res = p_glGetUniformLocation(p3d, "uResTime"), u_t = p_glGetUniformLocation(p3d, "uTime");

    GLuint fsc = p_glCreateShader(GL_FRAGMENT_SHADER); p_glShaderSource(fsc, 1, &FS_CAS3, NULL); p_glCompileShader(fsc);
    GLuint pcas = p_glCreateProgram(); p_glAttachShader(pcas, vs); p_glAttachShader(pcas, fsc); p_glLinkProgram(pcas);
    int uc_t = p_glGetUniformLocation(pcas, "uTex"), uc0 = p_glGetUniformLocation(pcas, "uCon0"), uc1 = p_glGetUniformLocation(pcas, "uCon1");

    GLuint fsb = p_glCreateShader(GL_FRAGMENT_SHADER); p_glShaderSource(fsb, 1, &FS_BIL, NULL); p_glCompileShader(fsb);
    GLuint pbil = p_glCreateProgram(); p_glAttachShader(pbil, vs); p_glAttachShader(pbil, fsb); p_glLinkProgram(pbil);
    int ub_t = p_glGetUniformLocation(pbil, "uTex"), ub0 = p_glGetUniformLocation(pbil, "uCon0");

    // Output AHB FBO (bila show=1 -> tampil ke /dev/fb0!)
    __typeof__(&AHardwareBuffer_allocate) alloc = dlsym(nw, "AHardwareBuffer_allocate");
    __typeof__(&AHardwareBuffer_describe) desc = dlsym(nw, "AHardwareBuffer_describe");
    const nh_t *(*get_nh)(const AHardwareBuffer *) = dlsym(nw, "AHardwareBuffer_getNativeHandle");
    PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC pcb = dlsym(ld, "eglGetNativeClientBufferANDROID");
    PFNEGLCREATEIMAGEKHRPROC pimg = (PFNEGLCREATEIMAGEKHRPROC)dlsym(el, "eglCreateImageKHR");

    GLuint out_fbo[2]; int out_fd[2]; uint32_t stride_px = PANEL_W;
    for (int i = 0; i < 2; i++) {
        AHardwareBuffer_Desc d = {PANEL_W, PANEL_H, 1, AHARDWAREBUFFER_FORMAT_R8G8B8A8_UNORM,
            AHARDWAREBUFFER_USAGE_GPU_COLOR_OUTPUT | AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE |
            AHARDWAREBUFFER_USAGE_CPU_READ_OFTEN | AHARDWAREBUFFER_USAGE_COMPOSER_OVERLAY, 0, 0, 0};
        AHardwareBuffer *b = NULL; alloc(&d, &b); desc(b, &d); stride_px = d.stride; out_fd[i] = get_nh(b)->data[0];
        const EGLint ia[] = {EGL_IMAGE_PRESERVED_KHR, EGL_TRUE, EGL_NONE};
        EGLImageKHR im = pimg(dpy, EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, pcb(b), ia);
        GLuint rb; p_glGenRenderbuffers(1, &rb); p_glBindRenderbuffer(GL_RENDERBUFFER, rb); p_rbimg(GL_RENDERBUFFER, im);
        p_glGenFramebuffers(1, &out_fbo[i]); p_glBindFramebuffer(GL_FRAMEBUFFER, out_fbo[i]);
        p_glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_RENDERBUFFER, rb);
    }

    int fb = show ? open("/dev/fb0", O_RDWR) : -1;
    printf("=== REAL 3D BENCHMARK (Adreno 505: %s) ===\n", (const char *)p_glGetString(GL_RENDERER));
    printf("%-28s %9s %9s %8s %8s\n", "Mode", "Render", "Avg(ms)", "FPS", "vs OFF");
    printf("------------------------------------------------------------------\n");

    const struct { const char *name; int w, h, mode; } cases[] = {
        {"FSR OFF (Native 100%)",     720, 1280, 0},
        {"UltraQ 77% + FastCAS 3tap", 554,  986, 2},
        {"Quality 67% + FastCAS 3tap",480,  854, 2},
        {"Balanced 59% + FastCAS 3t", 424,  754, 2},
        {"Perf 50% + FastCAS 3tap",   360,  640, 2},
        {"Quality 67% + Bilinear",    480,  854, 1},
    };
    double base_fps = 0.0;
    for (size_t ci = 0; ci < 6; ci++) {
        int rw = cases[ci].w, rh = cases[ci].h, md = cases[ci].mode;
        GLuint rt_tex = 0, rt_fbo = 0;
        if (md != 0) {
            p_glGenTextures(1, &rt_tex); p_glBindTexture(GL_TEXTURE_2D, rt_tex);
            p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
            p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
            p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
            p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
            p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, rw, rh, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
            p_glGenFramebuffers(1, &rt_fbo); p_glBindFramebuffer(GL_FRAMEBUFFER, rt_fbo);
            p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, rt_tex, 0);
        }
        int warmup = 8, frames = 45, idx = 0;
        for (int i = 0; i < warmup; i++) {
            p_glBindFramebuffer(GL_FRAMEBUFFER, md ? rt_fbo : out_fbo[idx]);
            p_glViewport(0, 0, rw, rh);
            p_glUseProgram(p3d); p_glUniform4f(u_res, (float)rw, (float)rh, 1.0f/rw, 1.0f/rh); p_glUniform1f(u_t, i*0.03f);
            p_glDrawArrays(GL_TRIANGLES, 0, 3);
            if (md) {
                p_glBindFramebuffer(GL_FRAMEBUFFER, out_fbo[idx]); p_glViewport(0, 0, PANEL_W, PANEL_H);
                p_glBindTexture(GL_TEXTURE_2D, rt_tex);
                if (md == 2) { p_glUseProgram(pcas); p_glUniform1i(uc_t, 0); p_glUniform4f(uc0, 0.7f, 1.0f/PANEL_W, 1.0f/PANEL_H, 0.f); p_glUniform4f(uc1, 1.0f/rw, 1.0f/rh, 0.f, 0.f); }
                else         { p_glUseProgram(pbil); p_glUniform1i(ub_t, 0); p_glUniform4f(ub0, 0.f, 1.0f/PANEL_W, 1.0f/PANEL_H, 0.f); }
                p_glDrawArrays(GL_TRIANGLES, 0, 3);
            }
            p_glFinish();
        }
        double t0 = now_ms();
        for (int i = 0; i < frames; i++) {
            p_glBindFramebuffer(GL_FRAMEBUFFER, md ? rt_fbo : out_fbo[idx]);
            p_glViewport(0, 0, rw, rh);
            p_glUseProgram(p3d); p_glUniform4f(u_res, (float)rw, (float)rh, 1.0f/rw, 1.0f/rh); p_glUniform1f(u_t, i*0.05f);
            p_glDrawArrays(GL_TRIANGLES, 0, 3);
            if (md) {
                p_glBindFramebuffer(GL_FRAMEBUFFER, out_fbo[idx]); p_glViewport(0, 0, PANEL_W, PANEL_H);
                p_glBindTexture(GL_TEXTURE_2D, rt_tex);
                if (md == 2) { p_glUseProgram(pcas); p_glUniform1i(uc_t, 0); p_glUniform4f(uc0, 0.7f, 1.0f/PANEL_W, 1.0f/PANEL_H, 0.f); p_glUniform4f(uc1, 1.0f/rw, 1.0f/rh, 0.f, 0.f); }
                else         { p_glUseProgram(pbil); p_glUniform1i(ub_t, 0); p_glUniform4f(ub0, 0.f, 1.0f/PANEL_W, 1.0f/PANEL_H, 0.f); }
                p_glDrawArrays(GL_TRIANGLES, 0, 3);
            }
            p_glFinish();
            if (fb >= 0) { mdp_commit(fb, out_fd[idx], stride_px); idx ^= 1; }
        }
        double ms = (now_ms() - t0) / frames;
        double fps = 1000.0 / ms;
        if (ci == 0) base_fps = fps;
        printf("%-28s %3dx%-4d %9.2f %8.1f %+7.1f%%\n",
               cases[ci].name, rw, rh, ms, fps, (fps / base_fps - 1.0) * 100.0);
        if (rt_fbo) p_glDeleteFramebuffers(1, &rt_fbo);
        if (rt_tex) p_glDeleteTextures(1, &rt_tex);
    }
    if (fb >= 0) close(fb);
    return 0;
}
