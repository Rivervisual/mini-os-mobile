// Suntik sentuhan ke layar untuk uji beban: ditulis ke node evdev layar sentuh.
//   touch x1 y1 x2 y2 lama_ms   (koordinat layar 720x1280; titik sama = tap/tahan)
#include <fcntl.h>
#include <linux/input.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/ioctl.h>
#include <unistd.h>

static int fd;
static void ev(int type, int code, int value) {
    struct input_event e = {0};
    e.type = type;
    e.code = code;
    e.value = value;
    if (write(fd, &e, sizeof e) != sizeof e) { perror("tulis"); exit(1); }
}

int main(int argc, char **argv) {
    if (argc != 6) return 2;
    struct input_absinfo ax, ay;
    for (int i = 0; i < 16; i++) {
        char path[32];
        snprintf(path, sizeof path, "/dev/input/event%d", i);
        fd = open(path, O_RDWR);
        if (fd < 0) continue;
        if (!ioctl(fd, EVIOCGABS(ABS_MT_POSITION_X), &ax) && ax.maximum > 0 &&
            !ioctl(fd, EVIOCGABS(ABS_MT_POSITION_Y), &ay)) goto found;
        close(fd);
    }
    fprintf(stderr, "layar sentuh tidak ditemukan\n");
    return 1;
found:;
    int x1 = atoi(argv[1]), y1 = atoi(argv[2]), x2 = atoi(argv[3]), y2 = atoi(argv[4]), ms = atoi(argv[5]);
    int steps = ms / 8 + 1;
    static int id = 1000;
    ev(EV_ABS, ABS_MT_SLOT, 0);
    ev(EV_ABS, ABS_MT_TRACKING_ID, (id + getpid()) & 0x7fff);
    for (int i = 0; i <= steps; i++) {
        ev(EV_ABS, ABS_MT_POSITION_X, (x1 + (x2 - x1) * i / steps) * (ax.maximum + 1) / 720);
        ev(EV_ABS, ABS_MT_POSITION_Y, (y1 + (y2 - y1) * i / steps) * (ay.maximum + 1) / 1280);
        if (!i) ev(EV_KEY, BTN_TOUCH, 1);
        ev(EV_SYN, SYN_REPORT, 0);
        usleep(8000);
    }
    ev(EV_ABS, ABS_MT_TRACKING_ID, -1);
    ev(EV_KEY, BTN_TOUCH, 0);
    ev(EV_SYN, SYN_REPORT, 0);
    return 0;
}
