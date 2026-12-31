// Standalone ALSA speaker test untuk Redmi Note 8 Pro (begonia / mt6785-mt6359)
// Memakai ioctl kernel Linux <sound/asound.h> langsung (tanpa tinyalsa/libasound).
#include <errno.h>
#include <fcntl.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>
#include <sound/asound.h>

static int set_ctl_int(int cfd, const char *name, long val) {
    struct snd_ctl_elem_id id;
    memset(&id, 0, sizeof(id));
    id.iface = SNDRV_CTL_ELEM_IFACE_MIXER;
    strncpy((char *)id.name, name, sizeof(id.name) - 1);
    struct snd_ctl_elem_value v;
    memset(&v, 0, sizeof(v));
    v.id = id;
    v.value.integer.value[0] = val;
    int r = ioctl(cfd, SNDRV_CTL_IOCTL_ELEM_WRITE, &v);
    printf("ctl '%s'=%ld -> %d\n", name, val, r);
    return r;
}

static int set_ctl_enum(int cfd, const char *name, const char *item_name) {
    struct snd_ctl_elem_info info;
    memset(&info, 0, sizeof(info));
    info.id.iface = SNDRV_CTL_ELEM_IFACE_MIXER;
    strncpy((char *)info.id.name, name, sizeof(info.id.name) - 1);
    if (ioctl(cfd, SNDRV_CTL_IOCTL_ELEM_INFO, &info) < 0) {
        printf("ctl info '%s' err=%d\n", name, errno);
        return -1;
    }
    int found = -1;
    for (unsigned i = 0; i < info.value.enumerated.items; i++) {
        info.value.enumerated.item = i;
        if (ioctl(cfd, SNDRV_CTL_IOCTL_ELEM_INFO, &info) == 0) {
            if (strcmp(info.value.enumerated.name, item_name) == 0) {
                found = (int)i;
                break;
            }
        }
    }
    if (found < 0) {
        printf("ctl enum '%s' item '%s' not found\n", name, item_name);
        return -1;
    }
    struct snd_ctl_elem_value v;
    memset(&v, 0, sizeof(v));
    v.id = info.id;
    v.value.enumerated.item[0] = (unsigned)found;
    int r = ioctl(cfd, SNDRV_CTL_IOCTL_ELEM_WRITE, &v);
    printf("ctl '%s'='%s'(%d) -> %d\n", name, item_name, found, r);
    return r;
}

static void set_interval(struct snd_interval *iv, unsigned int min_v, unsigned int max_v) {
    iv->min = min_v;
    iv->max = max_v;
    iv->openmin = 0;
    iv->openmax = 0;
    iv->integer = 1;
    iv->empty = 0;
}

static void mask_set(struct snd_mask *m, unsigned int bit) {
    memset(m, 0, sizeof(*m));
    m->bits[bit / 32] |= (1u << (bit % 32));
}

int main(int argc, char **argv) {
    const char *wav_path = argc > 1 ? argv[1] : "/gpuroot-real/vendor/etc/spk.wav";
    const char *pcm_dev  = argc > 2 ? argv[2] : "/dev/snd/pcmC0D0p";
    const char *mode     = argc > 3 ? argv[3] : "spk";
    int is_rcv = (strcmp(mode, "rcv") == 0);

    FILE *f = fopen(wav_path, "rb");
    if (!f) { perror("open wav"); return 1; }
    uint8_t hdr[44];
    if (fread(hdr, 1, 44, f) != 44) { perror("read wav hdr"); return 1; }
    uint16_t ch   = hdr[22] | (hdr[23] << 8);
    uint32_t rate = hdr[24] | (hdr[25] << 8) | (hdr[26] << 16) | (hdr[27] << 24);
    uint16_t bits = hdr[34] | (hdr[35] << 8);
    printf("mode=%s wav: %u Hz, %u ch, %u bit\n", mode, rate, ch, bits);

    int cfd = open("/dev/snd/controlC0", O_RDWR);
    if (cfd < 0) { perror("open controlC0"); return 1; }
    // Enable route sesuai /vendor/bin/playback.sh begonia
    if (is_rcv) {
        set_ctl_int(cfd, "ADDA_DL_CH1 DL1_CH1", 1);
        set_ctl_int(cfd, "ADDA_DL_CH2 DL1_CH2", 1);
        set_ctl_enum(cfd, "DAC In Mux", "Normal Path");
        set_ctl_enum(cfd, "RCV Mux", "Voice Playback");
    } else {
        set_ctl_int(cfd, "TFA98XX Firmware", 1);
        set_ctl_int(cfd, "Ext_Speaker_Amp Switch", 1);
        set_ctl_int(cfd, "I2S3_CH1 DL1_CH1", 1);
        set_ctl_int(cfd, "I2S3_CH2 DL1_CH2", 1);
        set_ctl_enum(cfd, "I2S3_HD_Mux", "Low_Jitter");
    }
    usleep(500000);

    int pfd = open(pcm_dev, O_RDWR);
    if (pfd < 0) { perror("open pcm"); return 1; }

    struct snd_pcm_hw_params hp;
    memset(&hp, 0, sizeof(hp));
    for (int i = 0; i < SNDRV_PCM_HW_PARAM_LAST_MASK - SNDRV_PCM_HW_PARAM_FIRST_MASK + 1; i++)
        memset(&hp.masks[i], 0xff, sizeof(hp.masks[i]));
    for (int i = 0; i < SNDRV_PCM_HW_PARAM_LAST_INTERVAL - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL + 1; i++) {
        hp.intervals[i].min = 0;
        hp.intervals[i].max = ~0u;
        hp.intervals[i].openmin = 0;
        hp.intervals[i].openmax = 0;
        hp.intervals[i].integer = 0;
        hp.intervals[i].empty = 0;
    }
    hp.rmask = ~0u;
    hp.cmask = 0;
    hp.info = ~0u;

    mask_set(&hp.masks[SNDRV_PCM_HW_PARAM_ACCESS - SNDRV_PCM_HW_PARAM_FIRST_MASK],
             SNDRV_PCM_ACCESS_RW_INTERLEAVED);
    // rcv uses 16-bit/32-bit; tfa98xx speaker amp on begonia requires S32_LE
    int out_bits = (!is_rcv && bits == 16) ? 32 : bits;
    int fmt = (out_bits == 32) ? SNDRV_PCM_FORMAT_S32_LE :
              (out_bits == 24) ? SNDRV_PCM_FORMAT_S24_LE : SNDRV_PCM_FORMAT_S16_LE;
    mask_set(&hp.masks[SNDRV_PCM_HW_PARAM_FORMAT - SNDRV_PCM_HW_PARAM_FIRST_MASK], (unsigned)fmt);
    mask_set(&hp.masks[SNDRV_PCM_HW_PARAM_SUBFORMAT - SNDRV_PCM_HW_PARAM_FIRST_MASK], SNDRV_PCM_SUBFORMAT_STD);
    set_interval(&hp.intervals[SNDRV_PCM_HW_PARAM_CHANNELS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], ch, ch);
    set_interval(&hp.intervals[SNDRV_PCM_HW_PARAM_RATE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], rate, rate);
    unsigned int period = 1024, periods = 4;
    set_interval(&hp.intervals[SNDRV_PCM_HW_PARAM_PERIOD_SIZE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], period, period);
    set_interval(&hp.intervals[SNDRV_PCM_HW_PARAM_PERIODS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], periods, periods);

    if (ioctl(pfd, SNDRV_PCM_IOCTL_HW_REFINE, &hp) < 0) {
        printf("HW_REFINE err=%d\n", errno);
        // Retry relaxing period_size/periods to let driver pick valid range
        memset(&hp.intervals[SNDRV_PCM_HW_PARAM_PERIOD_SIZE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], 0, sizeof(struct snd_interval));
        hp.intervals[SNDRV_PCM_HW_PARAM_PERIOD_SIZE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].max = ~0u;
        memset(&hp.intervals[SNDRV_PCM_HW_PARAM_PERIODS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL], 0, sizeof(struct snd_interval));
        hp.intervals[SNDRV_PCM_HW_PARAM_PERIODS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].max = ~0u;
        hp.rmask = ~0u;
        printf("HW_REFINE relaxed -> %d\n", ioctl(pfd, SNDRV_PCM_IOCTL_HW_REFINE, &hp));
    }
    period = hp.intervals[SNDRV_PCM_HW_PARAM_PERIOD_SIZE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].min;
    periods = hp.intervals[SNDRV_PCM_HW_PARAM_PERIODS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].min;
    printf("refined: rate=%u ch=%u period=%u periods=%u\n",
           hp.intervals[SNDRV_PCM_HW_PARAM_RATE - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].min,
           hp.intervals[SNDRV_PCM_HW_PARAM_CHANNELS - SNDRV_PCM_HW_PARAM_FIRST_INTERVAL].min,
           period, periods);
    if (ioctl(pfd, SNDRV_PCM_IOCTL_HW_PARAMS, &hp) < 0) {
        perror("HW_PARAMS");
        set_ctl_int(cfd, "I2S3_CH1 DL1_CH1", 0);
        set_ctl_int(cfd, "I2S3_CH2 DL1_CH2", 0);
        set_ctl_enum(cfd, "I2S3_HD_Mux", "Normal");
        close(pfd); close(cfd); return 1;
    }
    struct snd_pcm_sw_params sp;
    memset(&sp, 0, sizeof(sp));
    sp.tstamp_mode = SNDRV_PCM_TSTAMP_NONE;
    sp.period_step = 1;
    sp.avail_min = period;
    sp.start_threshold = period;
    sp.stop_threshold = period * periods;
    sp.silence_threshold = 0;
    sp.silence_size = 0;
    sp.boundary = period * periods;
    ioctl(pfd, SNDRV_PCM_IOCTL_SW_PARAMS, &sp);
    ioctl(pfd, SNDRV_PCM_IOCTL_PREPARE);

    unsigned int in_bpf = ch * (bits / 8);
    unsigned int out_bpf = ch * (out_bits / 8);
    uint8_t *in_buf = malloc(period * in_bpf);
    uint8_t *out_buf = (bits == 16) ? malloc(period * out_bpf) : in_buf;
    size_t nread, total = 0;
    while ((nread = fread(in_buf, 1, period * in_bpf, f)) > 0) {
        snd_pcm_uframes_t frames = nread / in_bpf;
        if (out_bits != bits) {
            const int16_t *src = (const int16_t *)in_buf;
            int32_t *dst = (int32_t *)out_buf;
            for (size_t i = 0; i < frames * ch; i++)
                dst[i] = ((int32_t)src[i]) << 16;
        }
        struct snd_xferi x = { .buf = out_buf, .frames = frames };
        if (ioctl(pfd, SNDRV_PCM_IOCTL_WRITEI_FRAMES, &x) < 0) {
            if (errno == EPIPE) {
                ioctl(pfd, SNDRV_PCM_IOCTL_PREPARE);
                continue;
            }
            perror("WRITEI_FRAMES");
            break;
        }
        total += nread;
    }
    ioctl(pfd, SNDRV_PCM_IOCTL_DRAIN);
    if (out_buf != in_buf) free(out_buf);
    free(in_buf);
    fclose(f);
    close(pfd);
    printf("played %zu bytes OK\n", total);

    // Disable route
    if (is_rcv) {
        set_ctl_int(cfd, "ADDA_DL_CH1 DL1_CH1", 0);
        set_ctl_int(cfd, "ADDA_DL_CH2 DL1_CH2", 0);
        set_ctl_enum(cfd, "RCV Mux", "Open");
    } else {
        set_ctl_int(cfd, "Ext_Speaker_Amp Switch", 0);
        set_ctl_int(cfd, "I2S3_CH1 DL1_CH1", 0);
        set_ctl_int(cfd, "I2S3_CH2 DL1_CH2", 0);
        set_ctl_enum(cfd, "I2S3_HD_Mux", "Normal");
    }
    close(cfd);
    return 0;
}
