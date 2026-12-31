// Standalone MediaTek CONSYS WMT helper (tanpa Android property_service).
// Melayani perintah "srh_rom_patch" di /dev/stpwmt dengan memanggil
// WMT_IOCTL_SET_ROM_PATCH_INFO untuk soc1_0_*_hdr.bin.
#include <fcntl.h>
#include <poll.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/ioctl.h>
#include <unistd.h>

#define WMT_IOC_MAGIC 0xa0
#define WMT_IOCTL_SET_STP_MODE       _IOW(WMT_IOC_MAGIC, 5, int)
#define WMT_IOCTL_SET_HIF_READY      _IOW(WMT_IOC_MAGIC, 13, int)
#define WMT_IOCTL_SET_PATCH_INFO     _IOW(WMT_IOC_MAGIC, 15, char *)
#define WMT_IOCTL_WMT_TELL_CHIPID    _IOW(WMT_IOC_MAGIC, 23, int)
#define WMT_IOCTL_SET_ROM_PATCH_INFO _IOW(WMT_IOC_MAGIC, 31, char *)

#define WMTDRV_TYPE_BT   0
#define WMTDRV_TYPE_WIFI 3
#define WMTDRV_TYPE_WMT  4

struct wmt_rom_patch_info {
    uint32_t type;
    uint8_t addRess[4];
    uint8_t patchName[256];
};

static int set_patch_cmd(int fd, unsigned long cmd, const char *dir, const char *name, uint32_t type) {
    char path[384];
    snprintf(path, sizeof(path), "%s/%s", dir, name);
    FILE *f = fopen(path, "rb");
    if (!f) {
        printf("wmt_helper: skip %s (tidak ada)\n", path);
        return -1;
    }
    uint8_t hdr[32];
    size_t n = fread(hdr, 1, sizeof(hdr), f);
    fclose(f);
    if (n < 28) {
        printf("wmt_helper: hdr pendek %s\n", name);
        return -1;
    }
    struct wmt_rom_patch_info info;
    memset(&info, 0, sizeof(info));
    info.type = type;
    memcpy(info.addRess, hdr + 0x18, 4);
    strncpy((char *)info.patchName, name, sizeof(info.patchName) - 1);
    int r = ioctl(fd, cmd, &info);
    printf("wmt_helper: cmd=0x%lx type=%u name=%s addr=%02x%02x%02x%02x ret=%d\n",
           cmd, type, name, info.addRess[0], info.addRess[1], info.addRess[2], info.addRess[3], r);
    fflush(stdout);
    return r;
}

static void register_all(int fd, const char *dir) {
    // 1. RAM patches for BT, Wi-Fi, MCU via WMT_IOCTL_SET_ROM_PATCH_INFO (ioctl 31)
    set_patch_cmd(fd, WMT_IOCTL_SET_ROM_PATCH_INFO, dir, "soc1_0_ram_bt_2a_1_hdr.bin", WMTDRV_TYPE_BT);
    set_patch_cmd(fd, WMT_IOCTL_SET_ROM_PATCH_INFO, dir, "soc1_0_ram_wifi_2a_1_hdr.bin", WMTDRV_TYPE_WIFI);
    set_patch_cmd(fd, WMT_IOCTL_SET_ROM_PATCH_INFO, dir, "soc1_0_ram_mcu_2a_1_hdr.bin", WMTDRV_TYPE_WMT);
    // 2. MCU ROM patch header via WMT_IOCTL_SET_PATCH_INFO (ioctl 15) — terpisah agar tidak menimpa type=4
    set_patch_cmd(fd, WMT_IOCTL_SET_PATCH_INFO, dir, "soc1_0_patch_mcu_2a_1_hdr.bin", WMTDRV_TYPE_WMT);
}

int main(int argc, char **argv) {
    const char *dir = argc > 1 ? argv[1] : "/gpuroot-real/vendor/firmware";
    int fd = open("/dev/stpwmt", O_RDWR);
    if (fd < 0) {
        perror("wmt_helper: open /dev/stpwmt");
        return 1;
    }
    int chipid = 0x6785;
    int rc = ioctl(fd, WMT_IOCTL_WMT_TELL_CHIPID, chipid);
    printf("wmt_helper: tell_chipid(0x%x) ret=%d\n", chipid, rc);
    // WMT_IOCTL_SET_STP_MODE packs: bits[3:0]=stp_mode (3=BTIF), bits[7:4]=fm_mode (1 or 2), bits[11:8]=ant_mode (0)
    int stp_mode = 3 | (2 << 4); // 0x23: BTIF + FM_I2C (fallback 0x13: BTIF + FM_COMM)
    int rm = ioctl(fd, WMT_IOCTL_SET_STP_MODE, stp_mode);
    if (rm < 0) {
        stp_mode = 3 | (1 << 4);
        rm = ioctl(fd, WMT_IOCTL_SET_STP_MODE, stp_mode);
    }
    int rr = ioctl(fd, WMT_IOCTL_SET_HIF_READY, 0);
    printf("wmt_helper: set_stp_mode(0x%x) ret=%d, hif_ready ret=%d\n", stp_mode, rm, rr);
    fflush(stdout);
    register_all(fd, dir);

    printf("wmt_helper: siap melayani /dev/stpwmt (dir=%s)\n", dir);
    fflush(stdout);

    struct pollfd pfd = {.fd = fd, .events = POLLIN};
    char buf[256];
    while (1) {
        int pr = poll(&pfd, 1, 5000);
        if (pr <= 0) continue;
        memset(buf, 0, sizeof(buf));
        ssize_t n = read(fd, buf, sizeof(buf) - 1);
        if (n <= 0) continue;
        printf("wmt_helper: cmd='%s' (%zd B)\n", buf, n);
        fflush(stdout);
        if (strstr(buf, "srh_rom_patch") || strstr(buf, "srh_patch")) {
            register_all(fd, dir);
            const char *resp = "resp_0";
            write(fd, resp, strlen(resp));
        } else if (strstr(buf, "pwr_on_conn")) {
            const char *resp = "resp_0";
            write(fd, resp, strlen(resp));
        }
    }
    close(fd);
    return 0;
}
