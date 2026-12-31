// Modul standalone FSR 1.0 (EASU + RCAS) untuk pipeline GLES 3.0 compositor Mini OS.
// Tidak mengubah file compositor yang ada; sambungkan lewat fsr_gl saat siap diintegrasi.
#ifndef MINI_OS_FSR_H
#define MINI_OS_FSR_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

// Preset skala standar ala AMD FidelityFX FSR 1.0.
typedef enum {
    FSR_PRESET_NATIVE = 0,        // 100% (bypass EASU, opsional RCAS saja)
    FSR_PRESET_ULTRA_QUALITY = 1, // ~77% per sumbu (rasio 1.3x)
    FSR_PRESET_QUALITY = 2,       // ~67% per sumbu (rasio 1.5x)
    FSR_PRESET_BALANCED = 3,      // ~59% per sumbu (rasio 1.7x)
    FSR_PRESET_PERFORMANCE = 4,   //  50% per sumbu (rasio 2.0x)
} fsr_preset;

typedef struct {
    int in_w, in_h;      // Resolusi frame input (render target game)
    int out_w, out_h;    // Resolusi output (panel / viewport)
    float sharpness;     // 0.0 = paling tajam (0 stop), 1.0 = lembut (2 stops)
    int enable_rcas;     // 1 = aktifkan pass RCAS setelah EASU, 0 = EASU saja
    int use_linear_luma; // Dicadangkan untuk mode warna linear; bawaan 0 (sRGB/gamma input)
} fsr_config;

// Konstanta shader EASU (2 x vec4) dan RCAS (1 x vec4).
typedef struct {
    float easu_con0[4]; // (inW/outW, inH/outH, -0.5, -0.5) untuk gl_FragCoord.xy pixel-center
    float easu_con1[4]; // (1/inW, 1/inH, inW, inH)
    float rcas_con0[4]; // (exp2(-stops), sharpness_limit, outW, outH)
} fsr_constants;

// Minimal subset pointer fungsi GLES3 agar modul tetap independen dari loader luar.
typedef struct {
    uint32_t (*create_shader)(uint32_t type);
    void (*shader_source)(uint32_t shader, int count, const char *const *str, const int *len);
    void (*compile_shader)(uint32_t shader);
    void (*get_shader_iv)(uint32_t shader, uint32_t pname, int *params);
    void (*get_shader_info_log)(uint32_t shader, int buf_size, int *len, char *log);
    void (*delete_shader)(uint32_t shader);

    uint32_t (*create_program)(void);
    void (*attach_shader)(uint32_t prog, uint32_t shader);
    void (*link_program)(uint32_t prog);
    void (*get_program_iv)(uint32_t prog, uint32_t pname, int *params);
    void (*get_program_info_log)(uint32_t prog, int buf_size, int *len, char *log);
    void (*delete_program)(uint32_t prog);

    void (*use_program)(uint32_t prog);
    int (*get_uniform_location)(uint32_t prog, const char *name);
    void (*uniform_1i)(int loc, int v0);
    void (*uniform_4f)(int loc, float v0, float v1, float v2, float v3);

    void (*gen_textures)(int n, uint32_t *tex);
    void (*bind_texture)(uint32_t target, uint32_t tex);
    void (*active_texture)(uint32_t texture);
    void (*tex_image_2d)(uint32_t target, int level, int internal_fmt, int w, int h,
                         int border, uint32_t fmt, uint32_t type, const void *data);
    void (*tex_parameter_i)(uint32_t target, uint32_t pname, int param);
    void (*delete_textures)(int n, const uint32_t *tex);

    void (*gen_framebuffers)(int n, uint32_t *fb);
    void (*bind_framebuffer)(uint32_t target, uint32_t fb);
    void (*framebuffer_texture_2d)(uint32_t target, uint32_t attachment,
                                   uint32_t tex_target, uint32_t tex, int level);
    uint32_t (*check_framebuffer_status)(uint32_t target);
    void (*delete_framebuffers)(int n, const uint32_t *fb);

    void (*viewport)(int x, int y, int w, int h);
    void (*disable)(uint32_t cap);
    void (*draw_arrays)(uint32_t mode, int first, int count);
} fsr_gl;

typedef struct {
    fsr_gl gl;
    fsr_config cfg;
    fsr_constants con;
    uint32_t easu_prog;
    uint32_t rcas_prog;
    uint32_t mid_tex; // Texture hasil EASU sebelum masuk RCAS
    uint32_t mid_fbo; // FBO target pass EASU
    int u_easu_tex, u_easu_con0, u_easu_con1;
    int u_rcas_tex, u_rcas_con0;
    int initialized;
} fsr_state;

// Hitung resolusi render input dari ukuran layar native & preset.
// Output selalu dibulatkan genap dan minimal 2x2 piksel agar aman untuk gralloc/YUV.
void fsr_compute_render_size(int out_w, int out_h, fsr_preset preset, int *in_w, int *in_h);

// Hitung konstanta numerik EASU & RCAS dari config (murni CPU, tanpa GL).
int fsr_compute_constants(const fsr_config *cfg, fsr_constants *out);

// Inisialisasi program GLES3 + buffer antara. Return 0 jika sukses, < 0 jika gagal.
int fsr_init(fsr_state *s, const fsr_gl *gl, const fsr_config *cfg,
             const char *vert_src, const char *easu_src, const char *rcas_src,
             char *err_buf, int err_buf_len);

// Ubah resolusi/sharpness saat runtime tanpa mengompilasi ulang shader jika hanya sharpness berubah.
int fsr_update_config(fsr_state *s, const fsr_config *cfg);

// Jalankan EASU (+ RCAS opsional) dari input_tex ke dst_fbo (0 = default framebuffer).
int fsr_dispatch(fsr_state *s, uint32_t input_tex, uint32_t dst_fbo);

// Bebaskan semua resource GL.
void fsr_destroy(fsr_state *s);

#ifdef __cplusplus
}
#endif

#endif // MINI_OS_FSR_H
