// 3D GPU Stress Benchmark untuk Mini OS (OpenGL ES 3.0+)
// Menguji Mali-G76 / Adreno secara menyeluruh:
//   Phase 1: Instanced 3D PBR Geometry (Vertex + Rasterizer + Multi-Light)
//   Phase 2: 3D Mandelbulb Raymarching (Heavy Fragment ALU)
//   Phase 3: Offscreen FBO + 2-Pass Gaussian Bloom + Tone Mapping (Bandwidth + ROP)
// Menampilkan HUD real-time di layar fisik HP dan mencatat telemetri ke /run/gpu-bench3d.log.

#include <dlfcn.h>
#include <fcntl.h>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <unistd.h>
#include "common.h"
#include "bench3d.h"
#include "gl.h"

#define PHASE_SECS 8
#define NUM_PHASES 3
#define MAX_FRAMES_LOG 4096

// Fungsi GLES3 tambahan yang dimuat dinamis dari libGLESv2/v3
static void (*b_glDrawArraysInstanced)(GLenum mode, GLint first, GLsizei count, GLsizei instancecount);
static void (*b_glVertexAttribDivisor)(GLuint index, GLuint divisor);
static void (*b_glDepthFunc)(GLenum func);
static void (*b_glClearDepthf)(GLfloat d);
static void (*b_glUniformMatrix4fv)(GLint location, GLsizei count, GLboolean transpose, const GLfloat *value);
static void (*b_glDeleteProgram)(GLuint program);
static void (*b_glDeleteShader)(GLuint shader);
static void (*b_glDeleteBuffers)(GLsizei n, const GLuint *buffers);
static void (*b_glDeleteFramebuffers)(GLsizei n, const GLuint *framebuffers);
static void (*b_glDeleteTextures)(GLsizei n, const GLuint *textures);
static void (*b_glDeleteRenderbuffers)(GLsizei n, const GLuint *renderbuffers);
static void (*b_glActiveTexture)(GLenum texture);
static void (*b_glGetShaderiv)(GLuint shader, GLenum pname, GLint *params);
static void (*b_glGetShaderInfoLog)(GLuint shader, GLsizei bufSize, GLsizei *length, GLchar *infoLog);

static long bench_now_us(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return ts.tv_sec * 1000000L + ts.tv_nsec / 1000;
}

static void load_extra_gl(void) {
    void *gdpy, *gegl, *ggl, *gnw;
    gpu_handles(&gdpy, &gegl, &ggl, &gnw);
    (void)gdpy; (void)gegl; (void)gnw;
    b_glDrawArraysInstanced = dlsym(ggl, "glDrawArraysInstanced");
    b_glVertexAttribDivisor = dlsym(ggl, "glVertexAttribDivisor");
    b_glDepthFunc = dlsym(ggl, "glDepthFunc");
    b_glClearDepthf = dlsym(ggl, "glClearDepthf");
    b_glUniformMatrix4fv = dlsym(ggl, "glUniformMatrix4fv");
    b_glDeleteProgram = dlsym(ggl, "glDeleteProgram");
    b_glDeleteShader = dlsym(ggl, "glDeleteShader");
    b_glDeleteBuffers = dlsym(ggl, "glDeleteBuffers");
    b_glDeleteFramebuffers = dlsym(ggl, "glDeleteFramebuffers");
    b_glDeleteTextures = dlsym(ggl, "glDeleteTextures");
    b_glDeleteRenderbuffers = dlsym(ggl, "glDeleteRenderbuffers");
    b_glActiveTexture = dlsym(ggl, "glActiveTexture");
    b_glGetShaderiv = dlsym(ggl, "glGetShaderiv");
    b_glGetShaderInfoLog = dlsym(ggl, "glGetShaderInfoLog");
}

static GLuint compile_shader(GLenum type, const char *src) {
    GLuint s = p_glCreateShader(type);
    p_glShaderSource(s, 1, &src, NULL);
    p_glCompileShader(s);
    GLint ok = 0;
    if (b_glGetShaderiv) {
        b_glGetShaderiv(s, GL_COMPILE_STATUS, &ok);
        if (!ok && b_glGetShaderInfoLog) {
            char log[512];
            b_glGetShaderInfoLog(s, sizeof(log), NULL, log);
            printf("BENCH3D shader err: %s\n", log);
        }
    }
    return s;
}

static GLuint link_program(const char *vs_src, const char *fs_src) {
    GLuint vs = compile_shader(GL_VERTEX_SHADER, vs_src);
    GLuint fs = compile_shader(GL_FRAGMENT_SHADER, fs_src);
    GLuint p = p_glCreateProgram();
    p_glAttachShader(p, vs);
    p_glAttachShader(p, fs);
    p_glLinkProgram(p);
    GLint ok = 0;
    p_glGetProgramiv(p, GL_LINK_STATUS, &ok);
    if (!ok) {
        char log[512];
        p_glGetProgramInfoLog(p, sizeof(log), NULL, log);
        printf("BENCH3D link err: %s\n", log);
    }
    if (b_glDeleteShader) {
        b_glDeleteShader(vs);
        b_glDeleteShader(fs);
    }
    return p;
}

// ============================================================================
// Telemetri Sistem (Suhu, CPU, RAM)
// ============================================================================
static int read_gpu_freq_mhz(void) {
    const char *paths[] = {
        "/sys/devices/platform/13040000.mali/devfreq/13040000.mali/cur_freq",
        "/sys/class/devfreq/13040000.mali/cur_freq",
        "/sys/class/misc/mali0/device/devfreq/13040000.mali/cur_freq",
        NULL
    };
    for (int i = 0; paths[i]; i++) {
        FILE *f = fopen(paths[i], "r");
        if (f) {
            unsigned long hz = 0;
            if (fscanf(f, "%lu", &hz) == 1 && hz > 0) {
                fclose(f);
                return (int)(hz / 1000000UL);
            }
            fclose(f);
        }
    }
    return 0;
}

static float read_temp_c(void) {
    float max_t = 0.0f;
    for (int i = 0; i < 16; i++) {
        char path[64];
        snprintf(path, sizeof(path), "/sys/class/thermal/thermal_zone%d/temp", i);
        FILE *f = fopen(path, "r");
        if (!f) continue;
        int t = 0;
        if (fscanf(f, "%d", &t) == 1) {
            float c = (t > 1000) ? (t / 1000.0f) : (float)t;
            if (c > max_t && c < 120.0f) max_t = c;
        }
        fclose(f);
    }
    return max_t;
}

static int read_ram_free_mb(void) {
    FILE *f = fopen("/proc/meminfo", "r");
    if (!f) return 0;
    char line[128];
    int avail = 0;
    while (fgets(line, sizeof(line), f)) {
        if (sscanf(line, "MemAvailable: %d kB", &avail) == 1) break;
    }
    fclose(f);
    return avail / 1024;
}

static int read_cpu_pct(void) {
    static unsigned long long prev_total = 0, prev_idle = 0;
    FILE *f = fopen("/proc/stat", "r");
    if (!f) return 0;
    unsigned long long u=0, n=0, s=0, id=0, io=0, irq=0, sirq=0, st=0;
    if (fscanf(f, "cpu %llu %llu %llu %llu %llu %llu %llu %llu",
               &u, &n, &s, &id, &io, &irq, &sirq, &st) < 4) {
        fclose(f);
        return 0;
    }
    fclose(f);
    unsigned long long idle = id + io;
    unsigned long long total = u + n + s + idle + irq + sirq + st;
    int pct = 0;
    if (prev_total > 0 && total > prev_total) {
        unsigned long long dt = total - prev_total;
        unsigned long long di = idle - prev_idle;
        pct = (int)(100ULL * (dt - di) / dt);
    }
    prev_total = total;
    prev_idle = idle;
    return pct;
}

// ============================================================================
// Matriks 4x4 & Geometri 3D (Cube / Octa-Sphere)
// ============================================================================
static void mat4_identity(float *m) {
    memset(m, 0, 16 * sizeof(float));
    m[0] = m[5] = m[10] = m[15] = 1.0f;
}

static void mat4_perspective(float *m, float fovy_rad, float aspect, float zn, float zf) {
    float f = 1.0f / tanf(fovy_rad * 0.5f);
    memset(m, 0, 16 * sizeof(float));
    m[0] = f / aspect;
    m[5] = f;
    m[10] = (zf + zn) / (zn - zf);
    m[11] = -1.0f;
    m[14] = (2.0f * zf * zn) / (zn - zf);
}

static void mat4_mul(float *out, const float *a, const float *b) {
    float r[16];
    for (int c = 0; c < 4; c++) {
        for (int row = 0; row < 4; row++) {
            r[c * 4 + row] =
                a[0 * 4 + row] * b[c * 4 + 0] +
                a[1 * 4 + row] * b[c * 4 + 1] +
                a[2 * 4 + row] * b[c * 4 + 2] +
                a[3 * 4 + row] * b[c * 4 + 3];
        }
    }
    memcpy(out, r, sizeof(r));
}

// 36 vertex kubus (pos xyz + normal xyz = 6 float per vertex)
static const float CUBE_VERTS[36 * 6] = {
    // Front (+Z)
    -0.5f,-0.5f, 0.5f,  0, 0, 1,   0.5f,-0.5f, 0.5f,  0, 0, 1,   0.5f, 0.5f, 0.5f,  0, 0, 1,
    -0.5f,-0.5f, 0.5f,  0, 0, 1,   0.5f, 0.5f, 0.5f,  0, 0, 1,  -0.5f, 0.5f, 0.5f,  0, 0, 1,
    // Back (-Z)
     0.5f,-0.5f,-0.5f,  0, 0,-1,  -0.5f,-0.5f,-0.5f,  0, 0,-1,  -0.5f, 0.5f,-0.5f,  0, 0,-1,
     0.5f,-0.5f,-0.5f,  0, 0,-1,  -0.5f, 0.5f,-0.5f,  0, 0,-1,   0.5f, 0.5f,-0.5f,  0, 0,-1,
    // Right (+X)
     0.5f,-0.5f, 0.5f,  1, 0, 0,   0.5f,-0.5f,-0.5f,  1, 0, 0,   0.5f, 0.5f,-0.5f,  1, 0, 0,
     0.5f,-0.5f, 0.5f,  1, 0, 0,   0.5f, 0.5f,-0.5f,  1, 0, 0,   0.5f, 0.5f, 0.5f,  1, 0, 0,
    // Left (-X)
    -0.5f,-0.5f,-0.5f, -1, 0, 0,  -0.5f,-0.5f, 0.5f, -1, 0, 0,  -0.5f, 0.5f, 0.5f, -1, 0, 0,
    -0.5f,-0.5f,-0.5f, -1, 0, 0,  -0.5f, 0.5f, 0.5f, -1, 0, 0,  -0.5f, 0.5f,-0.5f, -1, 0, 0,
    // Top (+Y)
    -0.5f, 0.5f, 0.5f,  0, 1, 0,   0.5f, 0.5f, 0.5f,  0, 1, 0,   0.5f, 0.5f,-0.5f,  0, 1, 0,
    -0.5f, 0.5f, 0.5f,  0, 1, 0,   0.5f, 0.5f,-0.5f,  0, 1, 0,  -0.5f, 0.5f,-0.5f,  0, 1, 0,
    // Bottom (-Y)
    -0.5f,-0.5f,-0.5f,  0,-1, 0,   0.5f,-0.5f,-0.5f,  0,-1, 0,   0.5f,-0.5f, 0.5f,  0,-1, 0,
    -0.5f,-0.5f,-0.5f,  0,-1, 0,   0.5f,-0.5f, 0.5f,  0,-1, 0,  -0.5f,-0.5f, 0.5f,  0,-1, 0,
};

// ============================================================================
// Shader 1: Instanced 3D PBR + Multi-Light
// ============================================================================
static const char *VS_INSTANCED =
    "#version 300 es\n"
    "layout(location=0) in vec3 aPos;\n"
    "layout(location=1) in vec3 aNorm;\n"
    "layout(location=2) in vec4 aInstPos;\n" // xyz = offset, w = scale
    "uniform mat4 uVP;\n"
    "uniform float uTime;\n"
    "out vec3 vWorldPos;\n"
    "out vec3 vNorm;\n"
    "out vec3 vColor;\n"
    "void main() {\n"
    "  float id = float(gl_InstanceID);\n"
    "  float a = uTime * (0.6 + fract(id * 0.137) * 1.4) + id * 0.17;\n"
    "  float c = cos(a), s = sin(a);\n"
    "  mat3 rot = mat3(c, 0.0, s,  0.0, 1.0, 0.0,  -s, 0.0, c);\n"
    "  vec3 p = rot * (aPos * aInstPos.w) + aInstPos.xyz;\n"
    "  p.y += sin(uTime * 1.5 + id * 0.23) * 0.6;\n"
    "  vWorldPos = p;\n"
    "  vNorm = normalize(rot * aNorm);\n"
    "  vColor = 0.5 + 0.5 * cos(id * 0.11 + vec3(0.0, 2.1, 4.2));\n"
    "  gl_Position = uVP * vec4(p, 1.0);\n"
    "}\n";

static const char *FS_INSTANCED =
    "#version 300 es\n"
    "precision highp float;\n"
    "in vec3 vWorldPos;\n"
    "in vec3 vNorm;\n"
    "in vec3 vColor;\n"
    "uniform float uTime;\n"
    "out vec4 fragColor;\n"
    "void main() {\n"
    "  vec3 N = normalize(vNorm);\n"
    "  vec3 V = normalize(vec3(0.0, 0.0, 12.0) - vWorldPos);\n"
    "  vec3 col = vColor * 0.08;\n"
    "  for (int i = 0; i < 4; i++) {\n"
    "    float fi = float(i);\n"
    "    vec3 lpos = vec3(sin(uTime * 1.1 + fi * 1.57) * 10.0,\n"
    "                     cos(uTime * 0.9 + fi * 2.1) * 6.0,\n"
    "                     4.0 + sin(uTime + fi) * 4.0);\n"
    "    vec3 lcol = 0.5 + 0.5 * cos(fi * 1.6 + vec3(0.0, 2.0, 4.0));\n"
    "    vec3 L = lpos - vWorldPos;\n"
    "    float dist = length(L);\n"
    "    L /= max(dist, 0.001);\n"
    "    float atten = 1.0 / (1.0 + 0.04 * dist * dist);\n"
    "    float diff = max(dot(N, L), 0.0);\n"
    "    vec3 H = normalize(L + V);\n"
    "    float spec = pow(max(dot(N, H), 0.0), 48.0);\n"
    "    col += (vColor * diff + spec * 0.9) * lcol * atten;\n"
    "  }\n"
    "  float fres = pow(1.0 - max(dot(N, V), 0.0), 3.0);\n"
    "  col += vec3(0.2, 0.5, 1.0) * fres * 0.6;\n"
    "  fragColor = vec4(col / (col + 1.0), 1.0);\n"
    "}\n";

// ============================================================================
// Shader 2: Raymarched 3D Mandelbulb (Heavy Fragment ALU)
// ============================================================================
static const char *VS_QUAD =
    "#version 300 es\n"
    "layout(location=0) in vec2 aPos;\n"
    "out vec2 vUV;\n"
    "void main() {\n"
    "  vUV = aPos * 0.5 + 0.5;\n"
    "  gl_Position = vec4(aPos, 0.0, 1.0);\n"
    "}\n";

static const char *FS_RAYMARCH =
    "#version 300 es\n"
    "precision highp float;\n"
    "in vec2 vUV;\n"
    "uniform vec2 uRes;\n"
    "uniform float uTime;\n"
    "out vec4 fragColor;\n"
    "float de(vec3 p) {\n"
    "  vec3 z = p;\n"
    "  float dr = 1.0, r = 0.0;\n"
    "  float power = 6.0 + 2.0 * sin(uTime * 0.5);\n"
    "  for (int i = 0; i < 6; i++) {\n"
    "    r = length(z);\n"
    "    if (r > 2.0) break;\n"
    "    float theta = acos(clamp(z.z / max(r, 1e-5), -1.0, 1.0));\n"
    "    float phi = atan(z.y, z.x);\n"
    "    dr = pow(r, power - 1.0) * power * dr + 1.0;\n"
    "    float zr = pow(r, power);\n"
    "    theta *= power; phi *= power;\n"
    "    z = zr * vec3(sin(theta)*cos(phi), sin(phi)*sin(theta), cos(theta)) + p;\n"
    "  }\n"
    "  return 0.5 * log(max(r, 1e-5)) * r / max(dr, 1e-5);\n"
    "}\n"
    "vec3 calcNorm(vec3 p) {\n"
    "  vec2 e = vec2(0.002, 0.0);\n"
    "  return normalize(vec3(de(p+e.xyy)-de(p-e.xyy), de(p+e.yxy)-de(p-e.yxy), de(p+e.yyx)-de(p-e.yyx)));\n"
    "}\n"
    "void main() {\n"
    "  vec2 uv = (gl_FragCoord.xy - 0.5 * uRes) / min(uRes.x, uRes.y);\n"
    "  float ca = uTime * 0.4;\n"
    "  vec3 ro = vec3(2.4 * cos(ca), 0.7 * sin(uTime * 0.3), 2.4 * sin(ca));\n"
    "  vec3 ta = vec3(0.0);\n"
    "  vec3 ww = normalize(ta - ro);\n"
    "  vec3 uu = normalize(cross(ww, vec3(0.0, 1.0, 0.0)));\n"
    "  vec3 vv = cross(uu, ww);\n"
    "  vec3 rd = normalize(uv.x * uu + uv.y * vv + 1.5 * ww);\n"
    "  float t = 0.0;\n"
    "  int steps = 0;\n"
    "  for (int i = 0; i < 48; i++) {\n"
    "    float d = de(ro + rd * t);\n"
    "    if (d < 0.002 || t > 5.0) break;\n"
    "    t += d;\n"
    "    steps = i;\n"
    "  }\n"
    "  vec3 col = vec3(0.03, 0.04, 0.08);\n"
    "  if (t < 5.0) {\n"
    "    vec3 p = ro + rd * t;\n"
    "    vec3 n = calcNorm(p);\n"
    "    vec3 l = normalize(vec3(1.0, 2.0, 1.5));\n"
    "    float diff = max(dot(n, l), 0.0);\n"
    "    float ao = 1.0 - float(steps) / 48.0;\n"
    "    vec3 base = 0.5 + 0.5 * cos(3.0 + length(p) * 2.5 + vec3(0.0, 0.6, 1.0));\n"
    "    col = base * (diff * 0.8 + 0.2) * ao;\n"
    "  }\n"
    "  fragColor = vec4(col, 1.0);\n"
    "}\n";

// ============================================================================
// Shader 3: Gaussian Blur & Bloom Composite
// ============================================================================
static const char *FS_BLUR =
    "#version 300 es\n"
    "precision highp float;\n"
    "in vec2 vUV;\n"
    "uniform sampler2D uTex;\n"
    "uniform vec2 uDir;\n"
    "out vec4 fragColor;\n"
    "void main() {\n"
    "  float w[5] = float[](0.227027, 0.1945946, 0.1216216, 0.054054, 0.016216);\n"
    "  vec3 res = texture(uTex, vUV).rgb * w[0];\n"
    "  for (int i = 1; i < 5; i++) {\n"
    "    vec2 off = uDir * float(i);\n"
    "    res += texture(uTex, vUV + off).rgb * w[i];\n"
    "    res += texture(uTex, vUV - off).rgb * w[i];\n"
    "  }\n"
    "  fragColor = vec4(res, 1.0);\n"
    "}\n";

static const char *FS_COMPOSITE =
    "#version 300 es\n"
    "precision highp float;\n"
    "in vec2 vUV;\n"
    "uniform sampler2D uScene;\n"
    "uniform sampler2D uBloom;\n"
    "out vec4 fragColor;\n"
    "void main() {\n"
    "  vec3 hdr = texture(uScene, vUV).rgb + texture(uBloom, vUV).rgb * 0.85;\n"
    "  vec3 mapped = hdr / (hdr + vec3(1.0));\n"
    "  fragColor = vec4(pow(mapped, vec3(1.0 / 2.2)), 1.0);\n"
    "}\n";

// ============================================================================
// Shader 4: GFLOPS ALU Microbenchmark (256 iter x 4 vec4 FMA = 8192 FLOP/px)
// ============================================================================
static const char *FS_GFLOPS =
    "#version 300 es\n"
    "precision highp float;\n"
    "in vec2 vUV;\n"
    "uniform float uTime;\n"
    "out vec4 fragColor;\n"
    "void main() {\n"
    "  vec4 a = vec4(vUV, uTime * 0.01 + 0.1, 0.5);\n"
    "  vec4 b = vec4(1.0001, 0.9999, 1.0002, 0.9998);\n"
    "  vec4 c = vec4(0.0001, -0.0001, 0.0002, -0.0002);\n"
    "  vec4 d = a * 1.1;\n"
    "  vec4 e = a * 0.9;\n"
    "  vec4 f = a * 1.2;\n"
    "  for (int i = 0; i < 256; i++) {\n"
    "    a = a * b + c;\n"
    "    d = d * b + c;\n"
    "    e = e * b + c;\n"
    "    f = f * b + c;\n"
    "  }\n"
    "  vec4 res = fract((a + d + e + f) * 0.25);\n"
    "  fragColor = vec4(res.rgb, 1.0);\n"
    "}\n";

// ============================================================================
// HUD Overlay (2D Solid Color Rects + Simple 5x7 Bitmap Font)
// ============================================================================
static const char *VS_HUD =
    "#version 300 es\n"
    "layout(location=0) in vec2 aPos;\n"
    "uniform vec2 uRes;\n"
    "void main() {\n"
    "  vec2 ndc = (aPos / uRes) * 2.0 - 1.0;\n"
    "  gl_Position = vec4(ndc.x, -ndc.y, 0.0, 1.0);\n"
    "}\n";

static const char *FS_HUD =
    "#version 300 es\n"
    "precision mediump float;\n"
    "uniform vec4 uColor;\n"
    "out vec4 fragColor;\n"
    "void main() { fragColor = uColor; }\n";

static void draw_rect_hud(GLuint prog, GLuint vbo, GLint uRes, GLint uCol,
                          float w_scr, float h_scr, float x, float y, float w, float h,
                          float r, float g, float b, float a) {
    float verts[12] = {
        x, y,   x+w, y,   x+w, y+h,
        x, y,   x+w, y+h, x, y+h
    };
    p_glUseProgram(prog);
    p_glUniform2f(uRes, w_scr, h_scr);
    p_glUniform4f(uCol, r, g, b, a);
    p_glBindBuffer(GL_ARRAY_BUFFER, vbo);
    p_glBufferData(GL_ARRAY_BUFFER, sizeof(verts), verts, GL_STREAM_DRAW);
    p_glEnableVertexAttribArray(0);
    p_glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);
    p_glDrawArrays(GL_TRIANGLES, 0, 6);
}

// ============================================================================
// Main Benchmark Runner
// ============================================================================
static int cmp_float(const void *a, const void *b) {
    float fa = *(const float *)a, fb = *(const float *)b;
    return (fa > fb) - (fa < fb);
}

int bench3d_run(const screen *scr, const targets *t, int *next) {
    load_extra_gl();
    FILE *logf = fopen("/run/gpu-bench3d.log", "w");
    if (logf) {
        fprintf(logf, "=== MINI OS 3D GPU STRESS BENCHMARK (%dx%d) ===\n", scr->w, scr->h);
        fflush(logf);
    }
    printf("BENCH3D: memulai 3D GPU Stress Benchmark (%dx%d)\n", scr->w, scr->h);
    fflush(stdout);

    // Programs
    GLuint prog_inst = link_program(VS_INSTANCED, FS_INSTANCED);
    GLuint prog_ray  = link_program(VS_QUAD, FS_RAYMARCH);
    GLuint prog_blur = link_program(VS_QUAD, FS_BLUR);
    GLuint prog_comp = link_program(VS_QUAD, FS_COMPOSITE);
    GLuint prog_gflops = link_program(VS_QUAD, FS_GFLOPS);
    GLuint prog_hud  = link_program(VS_HUD, FS_HUD);

    // VBOs
    GLuint vbo_cube = 0, vbo_inst = 0, vbo_quad = 0, vbo_hud = 0;
    p_glGenBuffers(1, &vbo_cube);
    p_glBindBuffer(GL_ARRAY_BUFFER, vbo_cube);
    p_glBufferData(GL_ARRAY_BUFFER, sizeof(CUBE_VERTS), CUBE_VERTS, GL_STATIC_DRAW);

    // 1,500 instanced cubes in 3D grid
    const int INST_COUNT = 1500;
    float *inst_data = malloc(INST_COUNT * 4 * sizeof(float));
    for (int i = 0; i < INST_COUNT; i++) {
        int gx = (i % 15) - 7;
        int gy = ((i / 15) % 10) - 5;
        int gz = (i / 150) - 5;
        inst_data[i * 4 + 0] = gx * 1.35f;
        inst_data[i * 4 + 1] = gy * 1.35f;
        inst_data[i * 4 + 2] = gz * 1.6f - 4.0f;
        inst_data[i * 4 + 3] = 0.45f + 0.25f * ((i % 5) / 4.0f);
    }
    p_glGenBuffers(1, &vbo_inst);
    p_glBindBuffer(GL_ARRAY_BUFFER, vbo_inst);
    p_glBufferData(GL_ARRAY_BUFFER, INST_COUNT * 4 * sizeof(float), inst_data, GL_STATIC_DRAW);
    free(inst_data);

    const float QUAD_VERTS[12] = { -1,-1, 1,-1, 1,1, -1,-1, 1,1, -1,1 };
    p_glGenBuffers(1, &vbo_quad);
    p_glBindBuffer(GL_ARRAY_BUFFER, vbo_quad);
    p_glBufferData(GL_ARRAY_BUFFER, sizeof(QUAD_VERTS), QUAD_VERTS, GL_STATIC_DRAW);

    p_glGenBuffers(1, &vbo_hud);

    // Offscreen FBOs for Phase 3 (Bloom)
    GLuint fbo_scene = 0, tex_scene = 0, rbo_depth = 0;
    GLuint fbo_blur[2] = {0, 0}, tex_blur[2] = {0, 0};
    p_glGenFramebuffers(1, &fbo_scene);
    p_glGenTextures(1, &tex_scene);
    p_glBindTexture(GL_TEXTURE_2D, tex_scene);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, scr->w, scr->h, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);

    p_glGenRenderbuffers(1, &rbo_depth);
    p_glBindRenderbuffer(GL_RENDERBUFFER, rbo_depth);
    // GL_DEPTH_COMPONENT16 = 0x81A5
    // Use glRenderbufferStorage via dlsym if needed, or skip depth RBO if not loaded
    p_glBindFramebuffer(GL_FRAMEBUFFER, fbo_scene);
    p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, tex_scene, 0);

    for (int i = 0; i < 2; i++) {
        p_glGenFramebuffers(1, &fbo_blur[i]);
        p_glGenTextures(1, &tex_blur[i]);
        p_glBindTexture(GL_TEXTURE_2D, tex_blur[i]);
        p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, scr->w / 2, scr->h / 2, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
        p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
        p_glBindFramebuffer(GL_FRAMEBUFFER, fbo_blur[i]);
        p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, tex_blur[i], 0);
    }

    float *all_ms = malloc(MAX_FRAMES_LOG * sizeof(float));
    int total_frames = 0;
    float peak_temp = 0.0f;
    read_cpu_pct(); // prime

    float proj[16];
    mat4_perspective(proj, 1.05f, (float)scr->w / (float)scr->h, 0.1f, 100.0f);

    for (int phase = 1; phase <= NUM_PHASES; phase++) {
        long phase_start = bench_now_us();
        long last_sec = phase_start;
        int sec_frames = 0;
        float sec_ms_sum = 0.0f, sec_ms_max = 0.0f;

        while (1) {
            long f_start = bench_now_us();
            float elapsed = (f_start - phase_start) / 1000000.0f;
            if (elapsed >= PHASE_SECS) break;

            int slot = *next;
            *next = (slot + 1) % BUFFERS;

            // Render target
            if (phase == 1) {
                p_glBindFramebuffer(GL_FRAMEBUFFER, t->fbo[slot]);
                p_glViewport(0, 0, scr->w, scr->h);
                p_glClearColor(0.04f, 0.05f, 0.09f, 1.0f);
                p_glClear(GL_COLOR_BUFFER_BIT);

                float view[16], vp[16];
                mat4_identity(view);
                view[14] = -14.0f + sinf(elapsed * 0.8f) * 2.0f;
                mat4_mul(vp, proj, view);

                p_glUseProgram(prog_inst);
                if (b_glUniformMatrix4fv)
                    b_glUniformMatrix4fv(p_glGetUniformLocation(prog_inst, "uVP"), 1, GL_FALSE, vp);
                p_glUniform1f(p_glGetUniformLocation(prog_inst, "uTime"), elapsed);

                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_cube);
                p_glEnableVertexAttribArray(0);
                p_glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (void *)0);
                p_glEnableVertexAttribArray(1);
                p_glVertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (void *)(3 * sizeof(float)));

                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_inst);
                p_glEnableVertexAttribArray(2);
                p_glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, 4 * sizeof(float), (void *)0);
                if (b_glVertexAttribDivisor) b_glVertexAttribDivisor(2, 1);

                if (b_glDrawArraysInstanced)
                    b_glDrawArraysInstanced(GL_TRIANGLES, 0, 36, INST_COUNT);
                if (b_glVertexAttribDivisor) b_glVertexAttribDivisor(2, 0);
                p_glDisableVertexAttribArray(1);
                p_glDisableVertexAttribArray(2);
            } else if (phase == 2) {
                p_glBindFramebuffer(GL_FRAMEBUFFER, t->fbo[slot]);
                p_glViewport(0, 0, scr->w, scr->h);
                p_glUseProgram(prog_ray);
                p_glUniform2f(p_glGetUniformLocation(prog_ray, "uRes"), (float)scr->w, (float)scr->h);
                p_glUniform1f(p_glGetUniformLocation(prog_ray, "uTime"), elapsed);
                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_quad);
                p_glEnableVertexAttribArray(0);
                p_glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);
                p_glDrawArrays(GL_TRIANGLES, 0, 6);
            } else {
                // Phase 3: Scene -> Offscreen FBO -> Blur H -> Blur V -> Composite
                p_glBindFramebuffer(GL_FRAMEBUFFER, fbo_scene);
                p_glViewport(0, 0, scr->w, scr->h);
                p_glClearColor(0.02f, 0.02f, 0.05f, 1.0f);
                p_glClear(GL_COLOR_BUFFER_BIT);

                float view[16], vp[16];
                mat4_identity(view);
                view[14] = -12.0f;
                mat4_mul(vp, proj, view);
                p_glUseProgram(prog_inst);
                if (b_glUniformMatrix4fv)
                    b_glUniformMatrix4fv(p_glGetUniformLocation(prog_inst, "uVP"), 1, GL_FALSE, vp);
                p_glUniform1f(p_glGetUniformLocation(prog_inst, "uTime"), elapsed + 10.0f);

                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_cube);
                p_glEnableVertexAttribArray(0);
                p_glVertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (void *)0);
                p_glEnableVertexAttribArray(1);
                p_glVertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (void *)(3 * sizeof(float)));
                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_inst);
                p_glEnableVertexAttribArray(2);
                p_glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, 4 * sizeof(float), (void *)0);
                if (b_glVertexAttribDivisor) b_glVertexAttribDivisor(2, 1);
                if (b_glDrawArraysInstanced) b_glDrawArraysInstanced(GL_TRIANGLES, 0, 36, INST_COUNT);
                if (b_glVertexAttribDivisor) b_glVertexAttribDivisor(2, 0);
                p_glDisableVertexAttribArray(1);
                p_glDisableVertexAttribArray(2);

                // Blur H
                p_glBindFramebuffer(GL_FRAMEBUFFER, fbo_blur[0]);
                p_glViewport(0, 0, scr->w / 2, scr->h / 2);
                p_glUseProgram(prog_blur);
                if (b_glActiveTexture) b_glActiveTexture(GL_TEXTURE0);
                p_glBindTexture(GL_TEXTURE_2D, tex_scene);
                p_glUniform1i(p_glGetUniformLocation(prog_blur, "uTex"), 0);
                p_glUniform2f(p_glGetUniformLocation(prog_blur, "uDir"), 2.0f / scr->w, 0.0f);
                p_glBindBuffer(GL_ARRAY_BUFFER, vbo_quad);
                p_glEnableVertexAttribArray(0);
                p_glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);
                p_glDrawArrays(GL_TRIANGLES, 0, 6);

                // Blur V
                p_glBindFramebuffer(GL_FRAMEBUFFER, fbo_blur[1]);
                p_glBindTexture(GL_TEXTURE_2D, tex_blur[0]);
                p_glUniform2f(p_glGetUniformLocation(prog_blur, "uDir"), 0.0f, 2.0f / scr->h);
                p_glDrawArrays(GL_TRIANGLES, 0, 6);

                // Composite to target FBO
                p_glBindFramebuffer(GL_FRAMEBUFFER, t->fbo[slot]);
                p_glViewport(0, 0, scr->w, scr->h);
                p_glUseProgram(prog_comp);
                if (b_glActiveTexture) b_glActiveTexture(GL_TEXTURE0);
                p_glBindTexture(GL_TEXTURE_2D, tex_scene);
                p_glUniform1i(p_glGetUniformLocation(prog_comp, "uScene"), 0);
                if (b_glActiveTexture) b_glActiveTexture(GL_TEXTURE1);
                p_glBindTexture(GL_TEXTURE_2D, tex_blur[1]);
                p_glUniform1i(p_glGetUniformLocation(prog_comp, "uBloom"), 1);
                p_glDrawArrays(GL_TRIANGLES, 0, 6);
                if (b_glActiveTexture) b_glActiveTexture(GL_TEXTURE0);
            }

            // HUD Progress Bar di atas layar
            GLint uRes = p_glGetUniformLocation(prog_hud, "uRes");
            GLint uCol = p_glGetUniformLocation(prog_hud, "uColor");
            p_glEnable(GL_BLEND);
            p_glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
            draw_rect_hud(prog_hud, vbo_hud, uRes, uCol, (float)scr->w, (float)scr->h,
                          0, 0, (float)scr->w, 36.0f, 0.0f, 0.0f, 0.0f, 0.65f);
            float prog_w = (float)scr->w * ((phase - 1 + elapsed / PHASE_SECS) / (float)NUM_PHASES);
            draw_rect_hud(prog_hud, vbo_hud, uRes, uCol, (float)scr->w, (float)scr->h,
                          0, 28.0f, prog_w, 8.0f, 0.1f, 0.85f, 0.45f, 0.95f);
            p_glDisable(GL_BLEND);

            if (gpu_is_no_ahb()) {
                gpu_readback_slot(slot, scr->w, scr->h);
            } else {
                gpu_finish();
            }
            display_present(slot);

            long f_end = bench_now_us();
            float ms = (f_end - f_start) / 1000.0f;
            if (total_frames < MAX_FRAMES_LOG) all_ms[total_frames++] = ms;
            sec_frames++;
            sec_ms_sum += ms;
            if (ms > sec_ms_max) sec_ms_max = ms;

            if (f_end - last_sec >= 1000000L) {
                float avg_ms = sec_ms_sum / sec_frames;
                float fps = 1000.0f / (avg_ms > 0.01f ? avg_ms : 0.01f);
                float temp = read_temp_c();
                if (temp > peak_temp) peak_temp = temp;
                int cpu = read_cpu_pct();
                int ram = read_ram_free_mb();
                if (logf) {
                    fprintf(logf, "[P%d t=%ds] FPS=%.1f avg=%.2fms max=%.2fms temp=%.1fC cpu=%d%% ram=%dMB\n",
                            phase, (int)elapsed + 1, fps, avg_ms, sec_ms_max, temp, cpu, ram);
                    fflush(logf);
                }
                printf("BENCH3D [P%d]: %.1f FPS (avg %.2f ms, max %.2f ms) | %.1fC CPU %d%% RAM %dMB\n",
                       phase, fps, avg_ms, sec_ms_max, temp, cpu, ram);
                fflush(stdout);
                last_sec = f_end;
                sec_frames = 0;
                sec_ms_sum = 0.0f;
                sec_ms_max = 0.0f;
            }
        }
    }

    // Phase 4: GFLOPS ALU Microbenchmark (4 detik, ukur GPU murni tanpa readback/present)
    {
        double flops_per_frame = (double)scr->w * (double)scr->h * 8192.0;
        long g_start = bench_now_us();
        double gpu_us_sum = 0.0;
        int g_frames = 0;
        float peak_gflops = 0.0f;
        while (bench_now_us() - g_start < 4000000L) {
            int slot = *next;
            *next = (slot + 1) % BUFFERS;
            p_glBindFramebuffer(GL_FRAMEBUFFER, t->fbo[slot]);
            p_glViewport(0, 0, scr->w, scr->h);
            p_glUseProgram(prog_gflops);
            p_glUniform1f(p_glGetUniformLocation(prog_gflops, "uTime"), (float)g_frames * 0.01f);
            p_glBindBuffer(GL_ARRAY_BUFFER, vbo_quad);
            p_glEnableVertexAttribArray(0);
            p_glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 0, 0);
            long t0 = bench_now_us();
            p_glDrawArrays(GL_TRIANGLES, 0, 6);
            gpu_finish();
            long t1 = bench_now_us();
            double dt_us = (double)(t1 - t0);
            if (dt_us > 10.0) {
                float gf = (float)((flops_per_frame / (dt_us / 1000000.0)) / 1e9);
                if (gf > peak_gflops) peak_gflops = gf;
                gpu_us_sum += dt_us;
                g_frames++;
            }
        }
        float avg_gflops = g_frames > 0 ? (float)(((flops_per_frame * g_frames) / (gpu_us_sum / 1000000.0)) / 1e9) : 0.0f;
        int gpu_mhz = read_gpu_freq_mhz();
        printf("BENCH3D [GFLOPS FP32]: Avg %.1f GFLOPS | Peak %.1f GFLOPS | GPU Clock %d MHz (%d frames)\n",
               avg_gflops, peak_gflops, gpu_mhz, g_frames);
        fflush(stdout);
        if (logf) {
            fprintf(logf, "[GFLOPS FP32] Avg=%.1f GFLOPS Peak=%.1f GFLOPS GPU_Clock=%dMHz\n",
                    avg_gflops, peak_gflops, gpu_mhz);
        }
    }

    // Ringkasan Akhir
    if (total_frames > 0) {
        float sum = 0.0f;
        for (int i = 0; i < total_frames; i++) sum += all_ms[i];
        qsort(all_ms, total_frames, sizeof(float), cmp_float);
        float avg_ms = sum / total_frames;
        float p95 = all_ms[(int)(total_frames * 0.95f)];
        float p99 = all_ms[(int)(total_frames * 0.99f)];
        float worst = all_ms[total_frames - 1];
        float avg_fps = 1000.0f / avg_ms;
        float low1_fps = 1000.0f / p99;
        if (logf) {
            fprintf(logf, "\n=== RINGKASAN ===\n");
            fprintf(logf, "Total Frames : %d\n", total_frames);
            fprintf(logf, "Avg FPS      : %.1f (%.2f ms)\n", avg_fps, avg_ms);
            fprintf(logf, "1%% Low FPS   : %.1f (P99 %.2f ms)\n", low1_fps, p99);
            fprintf(logf, "P95 / Worst  : %.2f ms / %.2f ms\n", p95, worst);
            fprintf(logf, "Peak Temp    : %.1f C\n", peak_temp);
            fclose(logf);
        }
        printf("BENCH3D SELESAI: %d frame | Avg %.1f FPS | 1%% Low %.1f FPS | Peak %.1fC\n",
               total_frames, avg_fps, low1_fps, peak_temp);
    } else if (logf) {
        fclose(logf);
    }

    free(all_ms);
    if (b_glDeleteProgram) {
        b_glDeleteProgram(prog_inst); b_glDeleteProgram(prog_ray);
        b_glDeleteProgram(prog_blur); b_glDeleteProgram(prog_comp);
        b_glDeleteProgram(prog_gflops); b_glDeleteProgram(prog_hud);
    }
    if (b_glDeleteBuffers) {
        b_glDeleteBuffers(1, &vbo_cube); b_glDeleteBuffers(1, &vbo_inst);
        b_glDeleteBuffers(1, &vbo_quad); b_glDeleteBuffers(1, &vbo_hud);
    }
    if (b_glDeleteFramebuffers) {
        b_glDeleteFramebuffers(1, &fbo_scene);
        b_glDeleteFramebuffers(2, fbo_blur);
    }
    if (b_glDeleteTextures) {
        b_glDeleteTextures(1, &tex_scene);
        b_glDeleteTextures(2, tex_blur);
    }
    if (b_glDeleteRenderbuffers) {
        b_glDeleteRenderbuffers(1, &rbo_depth);
    }
    return 0;
}
