// Menjalankan daftar gambar os-ui (crates/mini-gfx) di GPU. Lapisan disimpan di tekstur
// dan hanya digambar ulang bila isinya berubah.
#include <time.h>
#include "common.h"
#include "gl.h"

static long phase_us(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return t.tv_sec * 1000000L + t.tv_nsec / 1000;
}

static const char *VS =
    "#version 300 es\n"
    "uniform vec4 rect, part;\n"
    "uniform vec3 corner[4];\n"
    "uniform vec2 screen;\n"
    "uniform int mode;\n"
    "out vec2 local;\n" // posisi di dalam sumber QUAD
    "void main(){\n"
    "  vec2 c = vec2(gl_VertexID & 1, gl_VertexID >> 1);\n"
    "  vec2 p = rect.xy + c * rect.zw;\n" // baris 0 buffer = baris atas panel
    "  float w = 1.0;\n"
    "  local = c * part.zw;\n"
    "  if (mode == 4) { p = corner[gl_VertexID].xy; w = corner[gl_VertexID].z; }\n"
    "  gl_Position = vec4((p / screen * 2.0 - 1.0) * w, 0.0, w);\n"
    "}\n";

static const char *FS =
    "#version 300 es\n"
    "precision highp float;\n"
    "precision highp int;\n"
    "uniform vec4 rect, part, color, bottom, accent, radii, bcolor;\n"
    "uniform int opaque, grad_mode;\n"
    "in vec2 local;\n"
    "uniform float radius, border_w, blur, parallax, orbs;\n"
    "uniform int mode;\n"
    "uniform sampler2D tex;\n"
    "uniform vec2 screen;\n"
    "out vec4 o;\n"
    "float sd_round_box(vec2 p, vec2 b, vec4 r) {\n"
    "  // r = (tl, tr, br, bl); p berpusat di tengah kotak, y+ ke bawah.\n"
    "  vec2 s = step(0.0, p);\n"
    "  float rad = mix(mix(r.x, r.y, s.x), mix(r.w, r.z, s.x), s.y);\n"
    "  rad = clamp(rad, 0.0, min(b.x, b.y));\n"
    "  vec2 q = abs(p) - b + rad;\n"
    "  return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - rad;\n"
    "}\n"
    "void main(){\n"
    "  vec2 p = floor(gl_FragCoord.xy);\n"
    "  if (mode == 5) { o = texelFetch(tex, ivec2(p), 0); return; }\n"
    "  if (mode == 6) {\n" // OP_BOX: 4 sudut + solid/gradient + border tebal dalam 1 pass
    "    vec2 half_sz = rect.zw * 0.5;\n"
    "    vec2 lp = (gl_FragCoord.xy) - (rect.xy + half_sz);\n"
    "    float d = sd_round_box(lp, half_sz, radii);\n"
    "    float cov = clamp(0.5 - d, 0.0, 1.0);\n"
    "    if (cov <= 0.0) discard;\n"
    "    vec2 uv = clamp((gl_FragCoord.xy - rect.xy) / max(rect.zw, vec2(1.0)), 0.0, 1.0);\n"
    "    float t = grad_mode == 1 ? uv.x : (grad_mode == 2 ? uv.y : 0.0);\n"
    "    vec4 fill = vec4(mix(color.rgb, bottom.rgb, t), color.a);\n"
    "    if (border_w > 0.0) {\n"
    "      float inner = clamp(0.5 - (d + border_w), 0.0, 1.0);\n"
    "      float ring = clamp(cov - inner, 0.0, 1.0);\n"
    "      vec3 rgb = mix(fill.rgb, bcolor.rgb, ring);\n"
    "      float a = max(fill.a * inner, bcolor.a * ring) * (ring > 0.0 && fill.a <= 0.0 ? 1.0 : cov);\n"
    "      if (fill.a <= 0.0) { o = vec4(bcolor.rgb, bcolor.a * ring); return; }\n"
    "      o = vec4(rgb, fill.a * cov);\n"
    "      return;\n"
    "    }\n"
    "    o = vec4(fill.rgb, fill.a * cov);\n"
    "  } else if (mode == 7) {\n" // OP_SHADOW: drop-shadow analitik SDF
    "    vec2 bsz = max(rect.zw - 2.0 * blur, vec2(1.0));\n"
    "    vec2 half_sz = bsz * 0.5;\n"
    "    vec2 lp = gl_FragCoord.xy - (rect.xy + rect.zw * 0.5);\n"
    "    float d = sd_round_box(lp, half_sz, radii);\n"
    "    float a = 1.0 - smoothstep(-0.5, max(blur, 1.0), d);\n"
    "    if (a <= 0.0) discard;\n"
    "    o = vec4(color.rgb, color.a * a * a);\n"
    "  } else if (mode == 0) {\n" // kotak membulat: hanya sudut yang dihaluskan
    "    vec2 l = p - rect.xy + 0.5;\n"
    "    vec2 q = max(vec2(radius) - min(l, rect.zw - l), 0.0);\n"
    "    float a = q.x > 0.0 && q.y > 0.0 ? clamp((0.75 - length(q) + radius) / 1.5, 0.0, 1.0) : 1.0;\n"
    "    o = vec4(color.rgb, color.a * a);\n"
    "  } else if (mode == 4) {\n" // lapisan atau gambar, sudut membulat
    "    vec2 q = max(vec2(radius) - min(local, part.zw - local), 0.0);\n"
    "    if (q.x > 0.0 && q.y > 0.0 && length(q) > radius) discard;\n"
    "    vec4 t = texture(tex, (part.xy + local) / vec2(textureSize(tex, 0)));\n"
    "    o = vec4(t.rgb, (opaque == 1 ? 1.0 : t.a) * color.a);\n"
    "  } else if (mode == 3) {\n" // garis tepi 1 px
    "    vec2 l = p - rect.xy + 0.5;\n"
    "    vec2 q = max(vec2(radius) - min(l, rect.zw - l), 0.0);\n"
    "    float d = q.x > 0.0 && q.y > 0.0 ? radius - length(q) : min(min(l.x, rect.z - l.x), min(l.y, rect.w - l.y));\n"
    "    if (d < 0.0 || d >= 1.0) discard;\n"
    "    o = color;\n"
    "  } else if (mode == 1) {\n" // bentuk dari mask alpha (huruf, ikon)
    "    o = vec4(color.rgb, color.a * texelFetch(tex, ivec2(p - rect.xy + part.xy), 0).r);\n"
    "  } else {\n" // latar: gradasi + dua cahaya aurora, rumus sama dengan canvas.rs
    "    vec3 c = mix(color.rgb, bottom.rgb, p.y / screen.y);\n"
    "    vec2 d1 = p - screen * vec2(0.78, 0.22) - vec2(parallax * 0.14, 0.0);\n"
    "    vec2 d2 = p - screen * vec2(0.22, 0.76) - vec2(parallax * 0.08, 0.0);\n"
    "    float r1 = pow(screen.x * 0.62, 2.0), r2 = pow(screen.x * 0.58, 2.0);\n"
    "    c = mix(c, accent.rgb, orbs * max(r1 - dot(d1, d1), 0.0) / r1 * 48.0 / 256.0);\n"
    "    c = mix(c, vec3(14.0, 116.0, 210.0) / 255.0, orbs * max(r2 - dot(d2, d2), 0.0) / r2 * 28.0 / 256.0);\n"
    "    o = vec4(c, 1.0);\n"
    "  }\n"
    "}\n";


static const char *BATCH_VS =
    "#version 300 es\n"
    "layout(location=0) in vec2 a_pos;\n"
    "layout(location=1) in vec2 a_uv;\n"
    "layout(location=2) in vec4 a_col;\n"
    "uniform vec2 screen;\n"
    "out vec2 v_uv;\n"
    "out vec4 v_col;\n"
    "void main(){\n"
    "  v_uv = a_uv;\n"
    "  v_col = a_col;\n"
    "  gl_Position = vec4(a_pos / screen * 2.0 - 1.0, 0.0, 1.0);\n"
    "}\n";

static const char *BATCH_FS =
    "#version 300 es\n"
    "precision highp float;\n"
    "uniform sampler2D tex;\n"
    "in vec2 v_uv;\n"
    "in vec4 v_col;\n"
    "out vec4 o;\n"
    "void main(){\n"
    "  float m = texelFetch(tex, ivec2(floor(v_uv)), 0).r;\n"
    "  o = vec4(v_col.rgb, v_col.a * m);\n"
    "}\n";

#define MAX_TEX 4096
#define MAX_LAYER 128
#define ATLAS 1024
#define BATCH_MAX 256

typedef struct {
    float x, y, u, v, r, g, b, a;
} batch_vert;

static screen size;
static int new_textures, new_layers;
static long texture_bytes, tex_time_us, layer_time_us, draw_time_us;

void scene_stats(int *textures, long *bytes, int *layers) {
    *textures = new_textures, *bytes = texture_bytes, *layers = new_layers;
    new_textures = new_layers = texture_bytes = 0;
}

void scene_timings(long *tex_us, long *layer_us, long *draw_us) {
    *tex_us = tex_time_us, *layer_us = layer_time_us, *draw_us = draw_time_us;
    tex_time_us = layer_time_us = draw_time_us = 0;
}
static struct {
    GLuint prog, batch_prog, batch_vbo;
    int batch_screen;
    int batch_count;
    GLuint batch_tex;
    batch_vert batch[BATCH_MAX * 6];
    int rect, part, corner, screen, opaque, color, bottom, accent, radii, bcolor, border_w, blur, grad_mode, radius, parallax, orbs, mode;
    GLuint tex[MAX_TEX];
    GLuint layer_tex[MAX_LAYER], layer_fbo[MAX_LAYER];
    uint64_t layer_hash[MAX_LAYER];
    // Huruf dan ikon (mask alpha) berbagi satu tekstur: membuat tekstur per huruf mahal.
    GLuint atlas;
    int shelf_x, shelf_y, shelf_h;
    struct {
        short x, y, w, h; // w 0: tidak di atlas
    } glyph[MAX_TEX];
} g;

static void batch_flush(void) {
    if (!g.batch_count) return;
    int verts = g.batch_count * 6;
    p_glUseProgram(g.batch_prog);
    p_glBindTexture(GL_TEXTURE_2D, g.batch_tex);
    p_glBindBuffer(GL_ARRAY_BUFFER, g.batch_vbo);
    p_glBufferData(GL_ARRAY_BUFFER, (GLsizeiptr)sizeof(g.batch), 0, GL_STREAM_DRAW);
    p_glBufferSubData(GL_ARRAY_BUFFER, 0, (GLsizeiptr)(verts * sizeof(batch_vert)), g.batch);
    p_glEnableVertexAttribArray(0);
    p_glEnableVertexAttribArray(1);
    p_glEnableVertexAttribArray(2);
    p_glVertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, sizeof(batch_vert), (const void *)0);
    p_glVertexAttribPointer(1, 2, GL_FLOAT, GL_FALSE, sizeof(batch_vert), (const void *)8);
    p_glVertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, sizeof(batch_vert), (const void *)16);
    p_glDrawArrays(GL_TRIANGLES, 0, verts);
    p_glDisableVertexAttribArray(0);
    p_glDisableVertexAttribArray(1);
    p_glDisableVertexAttribArray(2);
    p_glBindBuffer(GL_ARRAY_BUFFER, 0);
    p_glUseProgram(g.prog);
    g.batch_count = 0;
}

static void batch_push_mask(GLuint tex, float x, float y, float w, float h, float sx, float sy, int32_t rgb, int alpha) {
    if (g.batch_count && g.batch_tex != tex) batch_flush();
    if (g.batch_count >= BATCH_MAX) batch_flush();
    g.batch_tex = tex;
    float r = ((rgb >> 16) & 255) / 255.f;
    float gr = ((rgb >> 8) & 255) / 255.f;
    float b = (rgb & 255) / 255.f;
    float a = alpha / 255.f;
    float x1 = x + w, y1 = y + h, u1 = sx + w, v1 = sy + h;
    batch_vert *v = &g.batch[g.batch_count * 6];
    v[0] = (batch_vert){x,  y,  sx, sy, r, gr, b, a};
    v[1] = (batch_vert){x1, y,  u1, sy, r, gr, b, a};
    v[2] = (batch_vert){x,  y1, sx, v1, r, gr, b, a};
    v[3] = (batch_vert){x1, y,  u1, sy, r, gr, b, a};
    v[4] = (batch_vert){x1, y1, u1, v1, r, gr, b, a};
    v[5] = (batch_vert){x,  y1, sx, v1, r, gr, b, a};
    g.batch_count++;
}

// Tempatkan mask di atlas; 0 bila tidak muat (dipakai tekstur sendiri).
static int pack(int id, int w, int h, const uint8_t *pixels) {
    if (g.glyph[id].w != w || g.glyph[id].h != h) {
        g.glyph[id].w = 0;
        if (w > 128 || h > 128) return 0;
        if (g.shelf_x + w > ATLAS) g.shelf_x = 0, g.shelf_y += g.shelf_h, g.shelf_h = 0;
        if (g.shelf_y + h > ATLAS) return 0;
        g.glyph[id].x = g.shelf_x, g.glyph[id].y = g.shelf_y, g.glyph[id].w = w, g.glyph[id].h = h;
        g.shelf_x += w;
        if (h > g.shelf_h) g.shelf_h = h;
    }
    p_glBindTexture(GL_TEXTURE_2D, g.atlas);
    p_glTexSubImage2D(GL_TEXTURE_2D, 0, g.glyph[id].x, g.glyph[id].y, w, h, GL_RED, GL_UNSIGNED_BYTE, pixels);
    return 1;
}

static GLuint new_texture(int filter) {
    GLuint t;
    p_glGenTextures(1, &t);
    p_glBindTexture(GL_TEXTURE_2D, t);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, filter);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, filter);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
    return t;
}

void scene_open(screen s) {
    size = s;
    GLuint prog = p_glCreateProgram();
    const char *src[] = {VS, FS};
    for (int i = 0; i < 2; i++) {
        GLuint sh = p_glCreateShader(i ? GL_FRAGMENT_SHADER : GL_VERTEX_SHADER);
        p_glShaderSource(sh, 1, &src[i], 0);
        p_glCompileShader(sh);
        p_glAttachShader(prog, sh);
    }
    p_glLinkProgram(prog);
    GLint ok = 0;
    p_glGetProgramiv(prog, GL_LINK_STATUS, &ok);
    if (!ok) {
        char log[1024] = {0};
        p_glGetProgramInfoLog(prog, sizeof log, 0, log);
        puts(log);
        die("shader", 0);
    }
    p_glUseProgram(prog);
    g.prog = prog;
#define LOC(n) g.n = p_glGetUniformLocation(prog, #n)
    LOC(rect);
    LOC(part);
    LOC(corner);
    LOC(screen);
    LOC(opaque);
    LOC(color);
    LOC(bottom);
    LOC(accent);
    LOC(radii);
    LOC(bcolor);
    LOC(border_w);
    LOC(blur);
    LOC(grad_mode);
    LOC(radius);
    LOC(parallax);
    LOC(orbs);
    LOC(mode);
    p_glUniform2f(g.screen, s.w, s.h);
    // Shader batch untuk deretan OP_MASK (huruf & ikon di atlas).
    GLuint bprog = p_glCreateProgram();
    const char *bsrc[] = {BATCH_VS, BATCH_FS};
    for (int i = 0; i < 2; i++) {
        GLuint sh = p_glCreateShader(i ? GL_FRAGMENT_SHADER : GL_VERTEX_SHADER);
        p_glShaderSource(sh, 1, &bsrc[i], 0);
        p_glCompileShader(sh);
        p_glAttachShader(bprog, sh);
    }
    p_glLinkProgram(bprog);
    ok = 0;
    p_glGetProgramiv(bprog, GL_LINK_STATUS, &ok);
    if (!ok) {
        char log[1024] = {0};
        p_glGetProgramInfoLog(bprog, sizeof log, 0, log);
        puts(log);
        die("batch shader", 0);
    }
    g.batch_prog = bprog;
    p_glUseProgram(bprog);
    g.batch_screen = p_glGetUniformLocation(bprog, "screen");
    p_glUniform2f(g.batch_screen, s.w, s.h);
    p_glGenBuffers(1, &g.batch_vbo);
    p_glBindBuffer(GL_ARRAY_BUFFER, g.batch_vbo);
    p_glBufferData(GL_ARRAY_BUFFER, (GLsizeiptr)sizeof(g.batch), 0, GL_STREAM_DRAW);
    p_glBindBuffer(GL_ARRAY_BUFFER, 0);
    p_glUseProgram(g.prog);
    p_glViewport(0, 0, s.w, s.h);
    p_glClearColor(0, 0, 0, 1);
    p_glDisable(GL_SCISSOR_TEST);
    p_glEnable(GL_BLEND);
    p_glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    p_glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    g.atlas = new_texture(GL_NEAREST);
    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_R8, ATLAS, ATLAS, 0, GL_RED, GL_UNSIGNED_BYTE, 0);
}

static void color_at(int loc, int32_t rgb, int alpha) {
    p_glUniform4f(loc, ((rgb >> 16) & 255) / 255.f, ((rgb >> 8) & 255) / 255.f, (rgb & 255) / 255.f, alpha / 255.f);
}


// Banyaknya argumen i32 tiap perintah, diindeks dengan nomor OP_*.
static const int ARGS[] = {0, 5, 7, 3, 7, 7, 3, 3, 0, 21, 5, 4, 14, 11};


// Latar aurora mahal per piksel: dihitung sekali ke tekstur, sesudahnya hanya disalin.
static void background(const int32_t *a, GLuint target) {
    static GLuint tex, fbo;
    static int32_t have[5];
    if (!fbo) {
        tex = new_texture(GL_NEAREST);
        p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, size.w, size.h, 0, GL_RGBA, GL_UNSIGNED_BYTE, 0);
        p_glGenFramebuffers(1, &fbo);
        p_glBindFramebuffer(GL_FRAMEBUFFER, fbo);
        p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, tex, 0);
        memset(have, 0xFF, sizeof have);
    }
    p_glUniform4f(g.rect, 0, 0, size.w, size.h);
    if (memcmp(have, a, sizeof have)) {
        memcpy(have, a, sizeof have);
        p_glBindFramebuffer(GL_FRAMEBUFFER, fbo);
        p_glUniform1i(g.mode, 2);
        color_at(g.color, a[0], 255);
        color_at(g.bottom, a[1], 255);
        color_at(g.accent, a[2], 255);
        p_glUniform1f(g.parallax, (float)a[3]);
        p_glUniform1f(g.orbs, (float)a[4]);
        p_glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    }
    p_glBindFramebuffer(GL_FRAMEBUFFER, target);
    p_glDisable(GL_BLEND);
    p_glUniform1i(g.mode, 5);
    p_glBindTexture(GL_TEXTURE_2D, tex);
    p_glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
    p_glEnable(GL_BLEND);
}

// Panjang isi lapisan (sampai END pasangannya, tidak termasuk END).
// Hash 64-bit sudah dikirim dari os-ui lewat argumen OP_TARGET (protokol v7).
static size_t block(const uint8_t *b, size_t len) {
    size_t i = 0;
    int depth = 0;
    while (i < len) {
        uint8_t op = b[i];
        if (op == OP_END && !depth--) break;
        if (op == OP_TARGET) depth++;
        if (op == 0 || op > OP_SHADOW || i + 1 + 4 * ARGS[op] > len) die("lapisan rusak", op);
        size_t n = 1 + 4 * ARGS[op];
        if (op == OP_TEXDEF || op == OP_IMGDEF) {
            int32_t a[3];
            memcpy(a, b + i + 1, sizeof a);
            n += (size_t)a[1] * (size_t)a[2] * (op == OP_IMGDEF ? 4 : 1);
        }
        i += n;
    }
    if (i >= len) die("lapisan tanpa akhir", 0);
    return i;
}

// Satu frame ke FBO `screen`. Semua panjang diperiksa: daftar berasal dari proses lain.
void scene_draw(const uint8_t *b, size_t len, uint32_t target) {
    long frame_t0 = phase_us();
    long layer_start[8] = {0};
    int depth = 0;
    GLuint stack[8] = {target};
    int clip_stack[8][4];
    int clip_depth = 0;
    // Pastikan state GL selalu milik scene_draw (mencegah pembajakan shader oleh fsr_pass).
    p_glUseProgram(g.prog);
    p_glViewport(0, 0, size.w, size.h);
    p_glEnable(GL_BLEND);
    p_glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
    p_glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
    p_glDisable(GL_SCISSOR_TEST);
    g.batch_count = 0;
    if (target || gpu_is_no_ahb()) {
        p_glBindFramebuffer(GL_FRAMEBUFFER, target);
        p_glClear(GL_COLOR_BUFFER_BIT);
    }
    size_t i = 0;
    while (i < len) {
        uint8_t op = b[i++];
        int32_t a[21];
        if (op == 0 || op > OP_SHADOW || i + 4 * ARGS[op] > len) die("daftar gambar rusak", op);
        memcpy(a, b + i, 4 * ARGS[op]);
        i += 4 * ARGS[op];
        if (op == OP_CLIP) {
            batch_flush();
            if (a[2] < 0 || a[3] < 0) {
                if (clip_depth > 0) clip_depth--;
            } else if (clip_depth < 8) {
                int x0 = a[0], y0 = a[1], x1 = a[0] + a[2], y1 = a[1] + a[3];
                if (clip_depth > 0) {
                    int *pr = clip_stack[clip_depth - 1];
                    if (x0 < pr[0]) x0 = pr[0];
                    if (y0 < pr[1]) y0 = pr[1];
                    if (x1 > pr[2]) x1 = pr[2];
                    if (y1 > pr[3]) y1 = pr[3];
                }
                if (x0 < 0) x0 = 0;
                if (y0 < 0) y0 = 0;
                if (x1 > size.w) x1 = size.w;
                if (y1 > size.h) y1 = size.h;
                clip_stack[clip_depth][0] = x0;
                clip_stack[clip_depth][1] = y0;
                clip_stack[clip_depth][2] = x1;
                clip_stack[clip_depth][3] = y1;
                clip_depth++;
            }
            if (clip_depth > 0) {
                int *cr = clip_stack[clip_depth - 1];
                int cw = cr[2] > cr[0] ? cr[2] - cr[0] : 0;
                int ch = cr[3] > cr[1] ? cr[3] - cr[1] : 0;
                p_glEnable(GL_SCISSOR_TEST);
                p_glScissor(cr[0], cr[1], cw, ch);
            } else {
                p_glDisable(GL_SCISSOR_TEST);
            }
            continue;
        }
        if (op == OP_TEXDEF || op == OP_IMGDEF) {
            batch_flush();
            long t0 = phase_us();
            size_t bytes = (size_t)a[1] * (size_t)a[2] * (op == OP_IMGDEF ? 4 : 1);
            if (a[0] < 0 || a[0] >= MAX_TEX || a[1] <= 0 || a[2] <= 0 || a[1] > 4096 || a[2] > 4096 || i + bytes > len)
                die("tekstur rusak", a[0]);
            if (op == OP_IMGDEF || !pack(a[0], a[1], a[2], b + i)) {
                if (op == OP_TEXDEF) g.glyph[a[0]].w = 0;
                if (!g.tex[a[0]]) g.tex[a[0]] = new_texture(op == OP_IMGDEF ? GL_LINEAR : GL_NEAREST);
                else p_glBindTexture(GL_TEXTURE_2D, g.tex[a[0]]); // id dipakai ulang: isi diganti
                if (op == OP_IMGDEF) {
                    // Sumber BGRA; kanal ditukar oleh tekstur, bukan oleh CPU.
                    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_SWIZZLE_R, GL_BLUE);
                    p_glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_SWIZZLE_B, GL_RED);
                    // Piksel di dalam pesan tidak sejajar 4 byte, dan driver lalu menyalinnya sepuluh
                    // kali lebih lambat (826 KB: 34 ms, bukan 3 ms).
                    static uint8_t *aligned;
                    static size_t room;
                    if (bytes > room && !(aligned = realloc(aligned, room = bytes))) die("memori tekstur", a[0]);
                    memcpy(aligned, b + i, bytes);
                    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, a[1], a[2], 0, GL_RGBA, GL_UNSIGNED_BYTE, aligned);
                } else {
                    p_glTexImage2D(GL_TEXTURE_2D, 0, GL_R8, a[1], a[2], 0, GL_RED, GL_UNSIGNED_BYTE, b + i);
                }
            }
            i += bytes;
            new_textures++;
            texture_bytes += bytes;
            tex_time_us += phase_us() - t0;
            continue;
        }
        if (op == OP_TARGET) {
            batch_flush();
            if (a[0] <= 0 || depth >= 7) die("lapisan rusak", a[0]);
            int k = a[0] % MAX_LAYER;
            uint64_t hash = (uint64_t)(uint32_t)a[1] | ((uint64_t)(uint32_t)a[2] << 32);
            size_t body = block(b + i, len - i);
            if (g.layer_fbo[k] && g.layer_hash[k] == hash) {
                i += body + 1; // isinya sama: tekstur lapisan dipakai lagi
                continue;
            }
            g.layer_hash[k] = hash;
            new_layers++;
            if (gpu_is_no_ahb()) {
                // Mali-G76 r25p0: bypass lazy layer_fbo, draw langsung ke target utama.
                GLuint cur = stack[depth];
                stack[++depth] = cur;
                continue;
            }
            if (!g.layer_fbo[k]) {
                g.layer_tex[k] = new_texture(GL_LINEAR);
                p_glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, size.w, size.h, 0, GL_RGBA, GL_UNSIGNED_BYTE, 0);
                p_glBindTexture(GL_TEXTURE_2D, 0);
                p_glFinish();
                p_glGenFramebuffers(1, &g.layer_fbo[k]);
                p_glBindFramebuffer(GL_FRAMEBUFFER, g.layer_fbo[k]);
                p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, g.layer_tex[k], 0);
            }
            stack[++depth] = g.layer_fbo[k];
            layer_start[depth] = phase_us();
            p_glBindFramebuffer(GL_FRAMEBUFFER, stack[depth]);
            p_glClear(GL_COLOR_BUFFER_BIT);
            continue;
        }
        if (op == OP_END) {
            batch_flush();
            if (!depth) die("lapisan rusak", 0);
            if (depth == 1 && layer_start[1]) layer_time_us += phase_us() - layer_start[1];
            layer_start[depth] = 0;
            if (stack[--depth]) p_glBindFramebuffer(GL_FRAMEBUFFER, stack[depth]);
            continue;
        }
        if (!target && !depth && !gpu_is_no_ahb()) continue; // di luar lapisan, tidak ada yang digambar
        if (op == OP_MASK) {
            if (a[4] < 0 || a[4] >= MAX_TEX) continue;
            int packed = g.glyph[a[4]].w;
            if (!packed && !g.tex[a[4]]) continue;
            GLuint tex = packed ? g.atlas : g.tex[a[4]];
            float sx = packed ? (float)g.glyph[a[4]].x : 0.f;
            float sy = packed ? (float)g.glyph[a[4]].y : 0.f;
            batch_push_mask(tex, (float)a[0], (float)a[1], (float)a[2], (float)a[3], sx, sy, a[5], a[6]);
            continue;
        }
        batch_flush();
        if (op == OP_HOLE) { // lubang: isi di bawahnya dikalikan (1 - alpha)
            p_glBlendFunc(GL_ZERO, GL_ONE_MINUS_SRC_ALPHA);
            p_glUniform1i(g.mode, 0);
            p_glUniform1f(g.radius, 0);
            p_glUniform4f(g.rect, a[0], a[1], a[2], a[3]);
            color_at(g.color, 0, a[4]);
            fprintf(stderr, "[draw]\n"); fflush(stderr);
        p_glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
            p_glBlendFuncSeparate(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA, GL_ONE, GL_ONE_MINUS_SRC_ALPHA);
            continue;
        }
        if (op == OP_GRAD) {
            background(a, stack[depth]);
            continue;
        } else if (op == OP_QUAD) {
            GLuint t = 0;
            if (a[1] >= 0) t = a[0] == 0 ? g.layer_tex[a[1] % MAX_LAYER] : a[1] < MAX_TEX ? g.tex[a[1]] : 0;
            if (!t) continue; // lapisan lama setelah daftar tekstur dimulai ulang
            float corner[12];
            memcpy(corner, a + 6, sizeof corner);
            p_glUniform1i(g.mode, 4);
            p_glBindTexture(GL_TEXTURE_2D, t);
            p_glUniform4f(g.part, a[2], a[3], a[4], a[5]);
            p_glUniform3fv(g.corner, 4, corner);
            // Radius diberikan dalam piksel tujuan; ubah ke piksel sumber lalu batasi agar
            // tidak membesar tak wajar saat elemen hampir tegak lurus (mendekati ±90°).
            float width = corner[3] - corner[0];
            float r_src = width > 1 ? (float)a[18] * (float)a[4] / width : (float)a[18];
            float r_max = (float)(a[4] < a[5] ? a[4] : a[5]) * 0.5f;
            if (r_src > r_max) r_src = r_max;
            if (r_src < 0.f) r_src = 0.f;
            p_glUniform1f(g.radius, r_src);
            color_at(g.color, 0, a[19]);
            p_glUniform1i(g.opaque, a[20]);
            // Gambar buram penuh tidak perlu membaca isi di bawahnya.
            if (a[20] && a[19] == 255 && a[18] <= 0) p_glDisable(GL_BLEND);
        } else if (op == OP_BOX) {
            p_glUniform4f(g.rect, a[0], a[1], a[2], a[3]);
            p_glUniform4f(g.radii, a[4], a[5], a[6], a[7]);
            // grad_mode == 3: border-only (fill transparan, border memakai alpha a[10]).
            color_at(g.color, a[8], a[13] == 3 ? 0 : a[10]);
            color_at(g.bottom, a[9], a[13] == 3 ? 0 : a[10]);
            p_glUniform1f(g.border_w, (float)a[11]);
            color_at(g.bcolor, a[12], a[10]);
            p_glUniform1i(g.grad_mode, a[13]);
            p_glUniform1i(g.mode, 6);
            if (a[10] >= 255 && a[11] == 0 && a[13] != 3 && a[4] == 0 && a[5] == 0 && a[6] == 0 && a[7] == 0) p_glDisable(GL_BLEND);
        } else if (op == OP_SHADOW) {
            int pad = a[8] > 1 ? a[8] : 1;
            p_glUniform4f(g.rect, a[0] - pad, a[1] - pad, a[2] + pad * 2, a[3] + pad * 2);
            p_glUniform4f(g.radii, a[4], a[5], a[6], a[7]);
            p_glUniform1f(g.blur, (float)pad);
            color_at(g.color, a[9], a[10]);
            p_glUniform1i(g.mode, 7);
        } else {
            p_glUniform4f(g.rect, a[0], a[1], a[2], a[3]);
            p_glUniform1i(g.mode, op == OP_RRECT ? 0 : 3);
            p_glUniform1f(g.radius, a[4]);
            color_at(g.color, a[5], a[6]);
            // Kotak pekat tanpa sudut bulat tidak perlu membaca isi framebuffer di bawahnya.
            if (op == OP_RRECT && a[4] <= 0 && a[6] >= 255) p_glDisable(GL_BLEND);
        }
        p_glDrawArrays(GL_TRIANGLE_STRIP, 0, 4);
        p_glEnable(GL_BLEND);
    }
    batch_flush();
    draw_time_us += phase_us() - frame_t0;
}
