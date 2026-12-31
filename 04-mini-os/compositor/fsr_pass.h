// Optional FastCAS upscaler pass untuk frame DMA-BUF app DockDroid (REQ_APP).
// Bawaan: off (0.0 ms GPU, zero-copy langsung ke MDP5).
// Toggle live tanpa reboot lewat /mnt/fsr_mode ("off", "3tap", "ultra") & /mnt/fsr_sharp ("0".."100").
#ifndef COMPOSITOR_FSR_PASS_H
#define COMPOSITOR_FSR_PASS_H

#include <stdint.h>

void fsr_pass_open(void *egl_dpy, void *egl_lib, void *gl_lib, void *nw_lib, int out_w, int out_h);

// Proses frame app DMA-BUF bila /mnt/fsr_mode != "off".
// same_frame=1 artinya isi buffer app sama dengan frame sebelumnya (REQ_APP_SAME): reuse hasil terakhir (0 ms).
// Return 1 bila output diproses ke *out_fd (dup'd, caller/panel menutupnya).
// Return 0 bila bypass (off atau gagal).
int fsr_pass_run(int app_fd, uint32_t offset, uint32_t stride_bytes, int rgba,
                 uint32_t src_w, uint32_t src_h, int same_frame,
                 int *out_fd, uint32_t *out_stride_bytes, uint32_t *out_w, uint32_t *out_h,
                 int *out_fence);

// Panggil tiap frame REQ_APP (baik FSR off maupun on) untuk memperbarui /mnt/fsr_fps.
void fsr_pass_tick_fps(void);

#endif
