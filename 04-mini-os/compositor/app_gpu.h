#pragma once
#include <stdint.h>
#include "common.h"

void app_gpu_open(void *egl_dpy, void *egl_lib, void *gl_lib, void *nw_lib,
                  int panel_w, int panel_h, int log_w, int log_h);
int app_gpu_ready(void);
// Return 1 bila frame Android berhasil dikomposit langsung oleh GPU ke target_fbo.
int app_gpu_composite(uint32_t target_fbo, const app_plane *app,
                      const int *fds, int num_fds,
                      const int32_t *ints, uint32_t num_ints);
