#include "fsr.h"

#include <math.h>
#include <stdio.h>
#include <string.h>

// Konstanta GLES3 agar tidak tergantung urutan include header vendor.
#define FSR_GL_VERTEX_SHADER             0x8B31u
#define FSR_GL_FRAGMENT_SHADER           0x8B30u
#define FSR_GL_COMPILE_STATUS            0x8B81u
#define FSR_GL_LINK_STATUS               0x8B82u
#define FSR_GL_TEXTURE0                  0x84C0u
#define FSR_GL_TEXTURE_2D                0x0DE1u
#define FSR_GL_TEXTURE_MIN_FILTER        0x2801u
#define FSR_GL_TEXTURE_MAG_FILTER        0x2800u
#define FSR_GL_TEXTURE_WRAP_S            0x2802u
#define FSR_GL_TEXTURE_WRAP_T            0x2803u
#define FSR_GL_NEAREST                   0x2600
#define FSR_GL_CLAMP_TO_EDGE             0x812F
#define FSR_GL_RGBA8                     0x8058
#define FSR_GL_RGBA                      0x1908u
#define FSR_GL_UNSIGNED_BYTE             0x1401u
#define FSR_GL_FRAMEBUFFER               0x8D40u
#define FSR_GL_COLOR_ATTACHMENT0         0x8CE0u
#define FSR_GL_FRAMEBUFFER_COMPLETE      0x8CD5u
#define FSR_GL_BLEND                     0x0BE2u
#define FSR_GL_DEPTH_TEST                0x0B71u
#define FSR_GL_CULL_FACE                 0x0B44u
#define FSR_GL_TRIANGLES                 0x0004u

static float clampf(float x, float lo, float hi) {
    if (x < lo) return lo;
    if (x > hi) return hi;
    return x;
}

static int round_even(float v) {
    int n = (int)lrintf(v);
    if (n < 2) n = 2;
    if (n & 1) n += 1;
    return n;
}

void fsr_compute_render_size(int out_w, int out_h, fsr_preset preset, int *in_w, int *in_h) {
    float scale = 1.0f;
    switch (preset) {
        case FSR_PRESET_ULTRA_QUALITY: scale = 1.0f / 1.3f; break;
        case FSR_PRESET_QUALITY:       scale = 1.0f / 1.5f; break;
        case FSR_PRESET_BALANCED:      scale = 1.0f / 1.7f; break;
        case FSR_PRESET_PERFORMANCE:   scale = 0.5f;        break;
        case FSR_PRESET_NATIVE:
        default:                       scale = 1.0f;        break;
    }
    int w = round_even((float)out_w * scale);
    int h = round_even((float)out_h * scale);
    if (w > out_w) w = out_w;
    if (h > out_h) h = out_h;
    if (in_w) *in_w = w;
    if (in_h) *in_h = h;
}

int fsr_compute_constants(const fsr_config *cfg, fsr_constants *out) {
    if (!cfg || !out) return -1;
    if (cfg->in_w < 2 || cfg->in_h < 2 || cfg->out_w < 2 || cfg->out_h < 2) return -2;

    float sx = (float)cfg->in_w / (float)cfg->out_w;
    float sy = (float)cfg->in_h / (float)cfg->out_h;

    // gl_FragCoord.xy sudah berpusat di (x + 0.5, y + 0.5), sehingga offset cukup -0.5
    // agar titik (0.5, 0.5) terpetakan tepat ke (0.5 * sx - 0.5, 0.5 * sy - 0.5).
    out->easu_con0[0] = sx;
    out->easu_con0[1] = sy;
    out->easu_con0[2] = -0.5f;
    out->easu_con0[3] = -0.5f;

    out->easu_con1[0] = 1.0f / (float)cfg->in_w;
    out->easu_con1[1] = 1.0f / (float)cfg->in_h;
    out->easu_con1[2] = (float)cfg->in_w;
    out->easu_con1[3] = (float)cfg->in_h;

    // RCAS: sharpness 0.0 -> 0 stop (paling tajam), 1.0 -> 2 stops (paling lembut).
    float stops = clampf(cfg->sharpness, 0.0f, 1.0f) * 2.0f;
    float sharp = exp2f(-stops);
    // Limit anti-ringing standar AMD FidelityFX: 0.25 - 1/16.
    const float limit = 0.25f - (1.0f / 16.0f);

    out->rcas_con0[0] = sharp;
    out->rcas_con0[1] = limit;
    out->rcas_con0[2] = (float)cfg->out_w;
    out->rcas_con0[3] = (float)cfg->out_h;
    return 0;
}

static void write_err(char *buf, int len, const char *msg) {
    if (buf && len > 0) {
        snprintf(buf, (size_t)len, "%s", msg ? msg : "error");
    }
}

static uint32_t compile_one(const fsr_gl *gl, uint32_t type, const char *src,
                            char *err_buf, int err_buf_len) {
    uint32_t sh = gl->create_shader(type);
    if (!sh) {
        write_err(err_buf, err_buf_len, "glCreateShader gagal");
        return 0;
    }
    gl->shader_source(sh, 1, &src, NULL);
    gl->compile_shader(sh);
    int ok = 0;
    gl->get_shader_iv(sh, FSR_GL_COMPILE_STATUS, &ok);
    if (!ok) {
        if (err_buf && err_buf_len > 0) {
            int written = 0;
            gl->get_shader_info_log(sh, err_buf_len, &written, err_buf);
            if (written == 0) write_err(err_buf, err_buf_len, "kompilasi shader gagal");
        }
        gl->delete_shader(sh);
        return 0;
    }
    return sh;
}

static uint32_t link_pair(const fsr_gl *gl, const char *vs_src, const char *fs_src,
                          char *err_buf, int err_buf_len) {
    uint32_t vs = compile_one(gl, FSR_GL_VERTEX_SHADER, vs_src, err_buf, err_buf_len);
    if (!vs) return 0;
    uint32_t fs = compile_one(gl, FSR_GL_FRAGMENT_SHADER, fs_src, err_buf, err_buf_len);
    if (!fs) {
        gl->delete_shader(vs);
        return 0;
    }
    uint32_t prog = gl->create_program();
    if (!prog) {
        gl->delete_shader(vs);
        gl->delete_shader(fs);
        write_err(err_buf, err_buf_len, "glCreateProgram gagal");
        return 0;
    }
    gl->attach_shader(prog, vs);
    gl->attach_shader(prog, fs);
    gl->link_program(prog);
    gl->delete_shader(vs);
    gl->delete_shader(fs);

    int ok = 0;
    gl->get_program_iv(prog, FSR_GL_LINK_STATUS, &ok);
    if (!ok) {
        if (err_buf && err_buf_len > 0) {
            int written = 0;
            gl->get_program_info_log(prog, err_buf_len, &written, err_buf);
            if (written == 0) write_err(err_buf, err_buf_len, "link program gagal");
        }
        gl->delete_program(prog);
        return 0;
    }
    return prog;
}

static int alloc_mid_target(fsr_state *s, char *err_buf, int err_buf_len) {
    const fsr_gl *gl = &s->gl;
    if (s->mid_tex) {
        gl->delete_textures(1, &s->mid_tex);
        s->mid_tex = 0;
    }
    if (s->mid_fbo) {
        gl->delete_framebuffers(1, &s->mid_fbo);
        s->mid_fbo = 0;
    }

    gl->gen_textures(1, &s->mid_tex);
    gl->bind_texture(FSR_GL_TEXTURE_2D, s->mid_tex);
    gl->tex_parameter_i(FSR_GL_TEXTURE_2D, FSR_GL_TEXTURE_MIN_FILTER, FSR_GL_NEAREST);
    gl->tex_parameter_i(FSR_GL_TEXTURE_2D, FSR_GL_TEXTURE_MAG_FILTER, FSR_GL_NEAREST);
    gl->tex_parameter_i(FSR_GL_TEXTURE_2D, FSR_GL_TEXTURE_WRAP_S, FSR_GL_CLAMP_TO_EDGE);
    gl->tex_parameter_i(FSR_GL_TEXTURE_2D, FSR_GL_TEXTURE_WRAP_T, FSR_GL_CLAMP_TO_EDGE);
    gl->tex_image_2d(FSR_GL_TEXTURE_2D, 0, FSR_GL_RGBA8,
                     s->cfg.out_w, s->cfg.out_h, 0,
                     FSR_GL_RGBA, FSR_GL_UNSIGNED_BYTE, NULL);

    gl->gen_framebuffers(1, &s->mid_fbo);
    gl->bind_framebuffer(FSR_GL_FRAMEBUFFER, s->mid_fbo);
    gl->framebuffer_texture_2d(FSR_GL_FRAMEBUFFER, FSR_GL_COLOR_ATTACHMENT0,
                               FSR_GL_TEXTURE_2D, s->mid_tex, 0);
    uint32_t st = gl->check_framebuffer_status(FSR_GL_FRAMEBUFFER);
    if (st != FSR_GL_FRAMEBUFFER_COMPLETE) {
        write_err(err_buf, err_buf_len, "FBO intermediate FSR tidak lengkap");
        return -1;
    }
    return 0;
}

int fsr_init(fsr_state *s, const fsr_gl *gl, const fsr_config *cfg,
             const char *vert_src, const char *easu_src, const char *rcas_src,
             char *err_buf, int err_buf_len) {
    if (!s || !gl || !cfg || !vert_src || !easu_src || !rcas_src) {
        write_err(err_buf, err_buf_len, "argumen NULL");
        return -1;
    }
    memset(s, 0, sizeof(*s));
    s->gl = *gl;
    s->cfg = *cfg;

    if (fsr_compute_constants(&s->cfg, &s->con) != 0) {
        write_err(err_buf, err_buf_len, "resolusi FSR tidak valid");
        return -2;
    }

    s->easu_prog = link_pair(gl, vert_src, easu_src, err_buf, err_buf_len);
    if (!s->easu_prog) {
        fsr_destroy(s);
        return -3;
    }
    s->rcas_prog = link_pair(gl, vert_src, rcas_src, err_buf, err_buf_len);
    if (!s->rcas_prog) {
        fsr_destroy(s);
        return -4;
    }

    s->u_easu_tex  = gl->get_uniform_location(s->easu_prog, "uInputTex");
    s->u_easu_con0 = gl->get_uniform_location(s->easu_prog, "uCon0");
    s->u_easu_con1 = gl->get_uniform_location(s->easu_prog, "uCon1");

    s->u_rcas_tex  = gl->get_uniform_location(s->rcas_prog, "uInputTex");
    s->u_rcas_con0 = gl->get_uniform_location(s->rcas_prog, "uCon0");

    if (alloc_mid_target(s, err_buf, err_buf_len) != 0) {
        fsr_destroy(s);
        return -5;
    }

    s->initialized = 1;
    return 0;
}

int fsr_update_config(fsr_state *s, const fsr_config *cfg) {
    if (!s || !s->initialized || !cfg) return -1;
    int need_realloc = (cfg->out_w != s->cfg.out_w || cfg->out_h != s->cfg.out_h);
    fsr_constants next_con;
    if (fsr_compute_constants(cfg, &next_con) != 0) return -2;

    s->cfg = *cfg;
    s->con = next_con;
    if (need_realloc) {
        return alloc_mid_target(s, NULL, 0);
    }
    return 0;
}

int fsr_dispatch(fsr_state *s, uint32_t input_tex, uint32_t dst_fbo) {
    if (!s || !s->initialized) return -1;
    const fsr_gl *gl = &s->gl;

    gl->disable(FSR_GL_BLEND);
    gl->disable(FSR_GL_DEPTH_TEST);
    gl->disable(FSR_GL_CULL_FACE);
    gl->viewport(0, 0, s->cfg.out_w, s->cfg.out_h);
    gl->active_texture(FSR_GL_TEXTURE0);

    // Pass 1: EASU (upscale ke mid_fbo jika RCAS aktif, atau langsung ke dst_fbo).
    gl->bind_framebuffer(FSR_GL_FRAMEBUFFER, s->cfg.enable_rcas ? s->mid_fbo : dst_fbo);
    gl->use_program(s->easu_prog);
    gl->bind_texture(FSR_GL_TEXTURE_2D, input_tex);
    gl->uniform_1i(s->u_easu_tex, 0);
    gl->uniform_4f(s->u_easu_con0,
                   s->con.easu_con0[0], s->con.easu_con0[1],
                   s->con.easu_con0[2], s->con.easu_con0[3]);
    gl->uniform_4f(s->u_easu_con1,
                   s->con.easu_con1[0], s->con.easu_con1[1],
                   s->con.easu_con1[2], s->con.easu_con1[3]);
    gl->draw_arrays(FSR_GL_TRIANGLES, 0, 3);

    if (!s->cfg.enable_rcas) {
        return 0;
    }

    // Pass 2: RCAS (robust contrast-adaptive sharpening ke dst_fbo).
    gl->bind_framebuffer(FSR_GL_FRAMEBUFFER, dst_fbo);
    gl->use_program(s->rcas_prog);
    gl->bind_texture(FSR_GL_TEXTURE_2D, s->mid_tex);
    gl->uniform_1i(s->u_rcas_tex, 0);
    gl->uniform_4f(s->u_rcas_con0,
                   s->con.rcas_con0[0], s->con.rcas_con0[1],
                   s->con.rcas_con0[2], s->con.rcas_con0[3]);
    gl->draw_arrays(FSR_GL_TRIANGLES, 0, 3);
    return 0;
}

void fsr_destroy(fsr_state *s) {
    if (!s) return;
    const fsr_gl *gl = &s->gl;
    if (s->easu_prog && gl->delete_program) gl->delete_program(s->easu_prog);
    if (s->rcas_prog && gl->delete_program) gl->delete_program(s->rcas_prog);
    if (s->mid_tex && gl->delete_textures) gl->delete_textures(1, &s->mid_tex);
    if (s->mid_fbo && gl->delete_framebuffers) gl->delete_framebuffers(1, &s->mid_fbo);
    memset(s, 0, sizeof(*s));
}
