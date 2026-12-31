#ifndef BENCH3D_H
#define BENCH3D_H

// Jalankan 3D GPU Stress Benchmark langsung di layar fisik melalui compositor.
// Mengembalikan 0 jika sukses.
int bench3d_run(const screen *scr, const targets *t, int *next);

#endif
