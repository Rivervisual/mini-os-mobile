// Standalone CPU + Memory synthetic benchmark for Redmi 3S (ARM64).
// Measures:
//   1. Single-core integer ALU (xorshift + mix) in Mops/s
//   2. Single-core FP32 FMA (vector-friendly loop) in MFLOPS
//   3. Multi-core (8 threads) integer ALU + scaling ratio
//   4. Sequential memory bandwidth (memcpy 32 MiB) in MB/s
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

#define INT_ITERS 80000000UL
#define FP_ITERS  40000000UL
#define MEM_BYTES (32UL * 1024UL * 1024UL)
#define MEM_LOOPS 20
#define THREADS   8

static double now_sec(void) {
    struct timespec t;
    clock_gettime(CLOCK_MONOTONIC, &t);
    return (double)t.tv_sec + (double)t.tv_nsec * 1e-9;
}

static volatile uint64_t g_sink_u64;
static volatile float g_sink_f32;

typedef struct {
    int id;
    uint64_t out;
} thr_arg_t;

static uint64_t run_int(uint64_t seed, unsigned long iters) {
    uint64_t x = seed ^ 0x9e3779b97f4a7c15ULL;
    for (unsigned long i = 0; i < iters; i++) {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        x = x * 0x2545F4914F6CDD1DULL + i;
    }
    return x;
}

static void *int_worker(void *arg) {
    thr_arg_t *a = (thr_arg_t *)arg;
    a->out = run_int((uint64_t)(a->id + 1), INT_ITERS);
    return NULL;
}

static float run_fp32(unsigned long iters) {
    float a = 1.00001f, b = 1.00002f, c = 0.99999f, d = 0.50001f;
    for (unsigned long i = 0; i < iters; i++) {
        a = a * c + b;
        b = b * d + a;
        c = c * 0.999999f + 0.000001f;
        d = d * 0.999998f + 0.000002f;
    }
    return a + b + c + d;
}

int main(void) {
    printf("=== CPU + MEMORY SYNTHETIC BENCHMARK (ARM64) ===\n");

    // 1. Single-core INT
    double t0 = now_sec();
    g_sink_u64 = run_int(1, INT_ITERS);
    double dt_int1 = now_sec() - t0;
    double mops1 = ((double)INT_ITERS / 1e6) / dt_int1;
    printf("INT  1-core : %7.1f ms | %8.1f Mops/s\n", dt_int1 * 1000.0, mops1);

    // 2. Single-core FP32 (4 ops * 2 = 8 FLOPs per iter)
    t0 = now_sec();
    g_sink_f32 = run_fp32(FP_ITERS);
    double dt_fp1 = now_sec() - t0;
    double mflops1 = ((double)FP_ITERS * 8.0 / 1e6) / dt_fp1;
    printf("FP32 1-core : %7.1f ms | %8.1f MFLOPS\n", dt_fp1 * 1000.0, mflops1);

    // 3. Multi-core INT (8 threads)
    pthread_t th[THREADS];
    thr_arg_t args[THREADS];
    t0 = now_sec();
    for (int i = 0; i < THREADS; i++) {
        args[i].id = i;
        pthread_create(&th[i], NULL, int_worker, &args[i]);
    }
    uint64_t sum = 0;
    for (int i = 0; i < THREADS; i++) {
        pthread_join(th[i], NULL);
        sum ^= args[i].out;
    }
    g_sink_u64 = sum;
    double dt_int8 = now_sec() - t0;
    double mops8 = ((double)INT_ITERS * THREADS / 1e6) / dt_int8;
    printf("INT  8-core : %7.1f ms | %8.1f Mops/s (scaling %.2fx)\n",
           dt_int8 * 1000.0, mops8, mops8 / mops1);

    // 4. Memory bandwidth (32 MiB memcpy)
    uint8_t *src = (uint8_t *)malloc(MEM_BYTES);
    uint8_t *dst = (uint8_t *)malloc(MEM_BYTES);
    if (!src || !dst) {
        printf("MEM  error  : malloc failed\n");
        return 1;
    }
    memset(src, 0x5A, MEM_BYTES);
    memset(dst, 0x00, MEM_BYTES);
    // Warmup
    memcpy(dst, src, MEM_BYTES);
    uint64_t mem_sink = 0;
    t0 = now_sec();
    for (int i = 0; i < MEM_LOOPS; i++) {
        memcpy(dst, src, MEM_BYTES);
        mem_sink += dst[(size_t)i * 4096];
        dst[0] = (uint8_t)i;
        __asm__ volatile("" : : "r"(dst), "r"(src) : "memory");
    }
    g_sink_u64 ^= mem_sink;
    double dt_mem = now_sec() - t0;
    double mbps = ((double)MEM_BYTES * MEM_LOOPS / (1024.0 * 1024.0)) / dt_mem;
    printf("MEM  memcpy : %7.1f ms | %8.1f MB/s (%d x 32 MiB)\n",
           dt_mem * 1000.0, mbps, MEM_LOOPS);
    free(src);
    free(dst);
    return 0;
}
