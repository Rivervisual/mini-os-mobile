/*
 * stpbt_vhci.c — H4 bridge daemon between MediaTek /dev/stpbt and Linux /dev/vhci
 *
 * Designed for Xiaomi Redmi Note 8 Pro (begonia, MT6785, kernel 4.14.141).
 *
 * Key safety invariants:
 *   1. Strict packet-type filtering:
 *        - /dev/vhci  -> /dev/stpbt : ONLY 0x01 (CMD), 0x02 (ACL), 0x03 (SCO).
 *          Drops 0xFF (HCI_VENDOR_PKT) such as the 4-byte controller-created
 *          event [0xFF, 0x00, id_lo, id_hi] emitted by hci_vhci.c.
 *        - /dev/stpbt -> /dev/vhci  : ONLY 0x02 (ACL), 0x03 (SCO), 0x04 (EVT).
 *   2. H4 framing state machine on /dev/stpbt:
 *        - Handles partial reads and coalesced multi-packet reads.
 *        - Writes exactly ONE complete H4 packet per write() to /dev/vhci.
 *   3. Dynamic /dev/vhci node creation:
 *        - Reads major:minor from /sys/class/misc/vhci/dev if /dev/vhci is absent.
 *   4. Full reopen on reset:
 *        - On EOF / error / POLLERR / POLLHUP from either side, closes BOTH
 *          /dev/stpbt and /dev/vhci so the kernel cleanly unregisters and
 *          re-registers hci0 (prevents stale BlueZ controller handles).
 *
 * Build (musl static aarch64):
 *   aarch64-linux-musl-gcc -static -O2 -Wall -Wextra -o stpbt_vhci stpbt_vhci.c
 *
 * Note: Verified against /root/kernel-begonia-q/drivers/bluetooth/hci_vhci.c:
 *   vhci_get_user() expects EXACTLY 2 bytes [0xFF, opcode] where opcode is
 *   HCI_PRIMARY (0x00) or HCI_AMP (0x01). Sending 3 bytes returns -EINVAL!
 *   In return, __vhci_create_device() emits a 4-byte vendor event
 *   [0xFF, opcode, id_lo, id_hi], which we drop and log.
 */

#define _GNU_SOURCE
#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>
#include <sys/sysmacros.h>
#include <sys/types.h>
#include <time.h>
#include <unistd.h>

/* H4 packet indicators */
#define HCI_COMMAND_PKT 0x01
#define HCI_ACLDATA_PKT 0x02
#define HCI_SCODATA_PKT 0x03
#define HCI_EVENT_PKT   0x04
#define HCI_VENDOR_PKT  0xFF

/* Controller type passed in vhci create command */
#define VHCI_CREATE_CMD 0x00
#define HCI_PRIMARY     0x00

/*
 * Maximum H4 frame size:
 *   1 (type) + 4 (ACL hdr) + 65535 (max 16-bit ACL payload) = 65540
 */
#define H4_MAX_FRAME 65540
#define RX_CHUNK_SZ  2048

#define DEFAULT_STPBT_PATH "/dev/stpbt"
#define DEFAULT_VHCI_PATH  "/dev/vhci"
#define DEFAULT_NVRAM_PATH "/gpuroot-real/mnt/vendor/nvdata/APCFG/APRDEB/BT_Addr"
#define VHCI_SYSFS_DEV     "/sys/class/misc/vhci/dev"

static volatile sig_atomic_t g_stop = 0;
static int g_verbose = 0;

static void on_signal(int sig) {
    (void)sig;
    g_stop = 1;
}

static void sleep_ms(int ms) {
    struct timespec ts;
    ts.tv_sec = ms / 1000;
    ts.tv_nsec = (long)(ms % 1000) * 1000000L;
    while (nanosleep(&ts, &ts) == -1 && errno == EINTR && !g_stop) {
        /* continue sleeping */
    }
}

/*
 * Ensure /dev/vhci exists by reading major:minor dynamically from sysfs.
 * Avoids hardcoding minor numbers on minimal BusyBox rootfs without devtmpfs.
 */
static int ensure_vhci_node(const char *path) {
    struct stat st;
    if (stat(path, &st) == 0 && S_ISCHR(st.st_mode)) {
        return 0;
    }

    FILE *f = fopen(VHCI_SYSFS_DEV, "r");
    if (!f) {
        fprintf(stderr, "[stpbt_vhci] %s missing and cannot open %s: %s\n",
                path, VHCI_SYSFS_DEV, strerror(errno));
        return -1;
    }

    unsigned int maj = 0, min = 0;
    int ok = (fscanf(f, "%u:%u", &maj, &min) == 2);
    fclose(f);
    if (!ok) {
        fprintf(stderr, "[stpbt_vhci] failed to parse major:minor from %s\n",
                VHCI_SYSFS_DEV);
        return -1;
    }

    unlink(path);
    if (mknod(path, S_IFCHR | 0660, makedev(maj, min)) != 0) {
        fprintf(stderr, "[stpbt_vhci] mknod(%s, %u:%u) failed: %s\n",
                path, maj, min, strerror(errno));
        return -1;
    }

    fprintf(stderr, "[stpbt_vhci] created %s (%u:%u)\n", path, maj, min);
    return 0;
}

/* Write all bytes reliably to a char device with short poll backoff on EAGAIN. */
static int write_all(int fd, const uint8_t *buf, size_t len) {
    size_t off = 0;
    int retries = 0;

    while (off < len && !g_stop) {
        ssize_t n = write(fd, buf + off, len - off);
        if (n > 0) {
            off += (size_t)n;
            retries = 0;
            continue;
        }
        if (n == -1 && errno == EINTR) {
            continue;
        }
        if (n == -1 && (errno == EAGAIN || errno == EWOULDBLOCK)) {
            if (++retries > 200) {
                errno = ETIMEDOUT;
                return -1;
            }
            struct pollfd pfd = { .fd = fd, .events = POLLOUT, .revents = 0 };
            (void)poll(&pfd, 1, 10);
            continue;
        }
        return -1;
    }
    return (off == len) ? 0 : -1;
}

/* Write a single complete H4 packet to packet-oriented /dev/vhci. */
static int write_vhci_packet(int vhci_fd, const uint8_t *pkt, size_t len) {
    int retries = 0;
    while (!g_stop) {
        ssize_t n = write(vhci_fd, pkt, len);
        if (n == (ssize_t)len) {
            return 0;
        }
        if (n >= 0) {
            fprintf(stderr, "[stpbt_vhci] short vhci write: %zd/%zu\n", n, len);
            return -1;
        }
        if (errno == EINTR) {
            continue;
        }
        if (errno == EAGAIN || errno == EWOULDBLOCK) {
            if (++retries > 200) {
                errno = ETIMEDOUT;
                return -1;
            }
            struct pollfd pfd = { .fd = vhci_fd, .events = POLLOUT, .revents = 0 };
            (void)poll(&pfd, 1, 10);
            continue;
        }
        return -1;
    }
    return -1;
}

/*
 * H4 streaming parser state machine for /dev/stpbt -> /dev/vhci.
 */
enum h4_state {
    H4_WAIT_TYPE = 0,
    H4_WAIT_HDR,
    H4_WAIT_PAYLOAD
};

struct h4_parser {
    enum h4_state state;
    uint8_t       buf[H4_MAX_FRAME];
    size_t        pos;
    size_t        hdr_need;
    size_t        total_need;
    unsigned long unknown_bytes;
};

static void h4_reset(struct h4_parser *p) {
    p->state = H4_WAIT_TYPE;
    p->pos = 0;
    p->hdr_need = 0;
    p->total_need = 0;
}

static int h4_header_len(uint8_t type) {
    switch (type) {
    case HCI_COMMAND_PKT: return 3; /* opcode(2) + plen(1) */
    case HCI_ACLDATA_PKT: return 4; /* handle(2) + len(2 LE) */
    case HCI_SCODATA_PKT: return 3; /* handle(2) + plen(1) */
    case HCI_EVENT_PKT:   return 2; /* evt(1)    + plen(1) */
    default:              return -1;
    }
}

static size_t h4_payload_len(const uint8_t *buf) {
    switch (buf[0]) {
    case HCI_COMMAND_PKT: return (size_t)buf[3];
    case HCI_ACLDATA_PKT: return (size_t)buf[3] | ((size_t)buf[4] << 8);
    case HCI_SCODATA_PKT: return (size_t)buf[3];
    case HCI_EVENT_PKT:   return (size_t)buf[2];
    default:              return 0;
    }
}

static int h4_allowed_from_stpbt(uint8_t type) {
    return (type == HCI_ACLDATA_PKT ||
            type == HCI_SCODATA_PKT ||
            type == HCI_EVENT_PKT);
}

static int h4_allowed_from_vhci(uint8_t type) {
    return (type == HCI_COMMAND_PKT ||
            type == HCI_ACLDATA_PKT ||
            type == HCI_SCODATA_PKT);
}

/* Feed raw bytes from /dev/stpbt and emit complete H4 packets to /dev/vhci. */
static int h4_feed(struct h4_parser *p, int vhci_fd,
                   const uint8_t *data, size_t len) {
    size_t i = 0;
    while (i < len && !g_stop) {
        if (p->state == H4_WAIT_TYPE) {
            uint8_t t = data[i++];
            int hlen = h4_header_len(t);
            if (hlen < 0) {
                p->unknown_bytes++;
                if (g_verbose || p->unknown_bytes == 1 || (p->unknown_bytes % 64) == 0) {
                    fprintf(stderr,
                            "[stpbt_vhci] stpbt->vhci dropped unexpected byte 0x%02x (total=%lu)\n",
                            t, p->unknown_bytes);
                }
                continue;
            }
            p->buf[0] = t;
            p->pos = 1;
            p->hdr_need = 1 + (size_t)hlen;
            p->total_need = p->hdr_need;
            p->state = H4_WAIT_HDR;
        } else if (p->state == H4_WAIT_HDR) {
            size_t avail = len - i;
            size_t want = p->hdr_need - p->pos;
            size_t take = (avail < want) ? avail : want;
            memcpy(p->buf + p->pos, data + i, take);
            p->pos += take;
            i += take;

            if (p->pos == p->hdr_need) {
                size_t plen = h4_payload_len(p->buf);
                if (p->hdr_need + plen > H4_MAX_FRAME) {
                    fprintf(stderr,
                            "[stpbt_vhci] invalid frame size %zu for type 0x%02x, resyncing\n",
                            p->hdr_need + plen, p->buf[0]);
                    h4_reset(p);
                    continue;
                }
                p->total_need = p->hdr_need + plen;
                if (plen == 0) {
                    goto emit_packet;
                }
                p->state = H4_WAIT_PAYLOAD;
            }
        } else { /* H4_WAIT_PAYLOAD */
            size_t avail = len - i;
            size_t want = p->total_need - p->pos;
            size_t take = (avail < want) ? avail : want;
            memcpy(p->buf + p->pos, data + i, take);
            p->pos += take;
            i += take;

            if (p->pos == p->total_need) {
emit_packet:
                if (h4_allowed_from_stpbt(p->buf[0])) {
                    if (g_verbose) {
                        fprintf(stderr, "[stpbt_vhci] stpbt->vhci len=%zu:", p->total_need);
                        for (size_t k = 0; k < p->total_need && k < 16; k++)
                            fprintf(stderr, " %02x", p->buf[k]);
                        fprintf(stderr, "\n");
                    }
                    if (write_vhci_packet(vhci_fd, p->buf, p->total_need) != 0) {
                        fprintf(stderr, "[stpbt_vhci] write to vhci failed: %s\n",
                                strerror(errno));
                        h4_reset(p);
                        return -1;
                    }
                } else {
                    fprintf(stderr,
                            "[stpbt_vhci] stpbt->vhci dropped disallowed type=0x%02x len=%zu\n",
                            p->buf[0], p->total_need);
                }
                h4_reset(p);
            }
        }
    }
    return 0;
}

/* Send a single HCI command over /dev/stpbt and wait for Command Complete/Status. */
static int mtk_send_hci_cmd(int fd, uint16_t opcode, const uint8_t *params, uint8_t plen) {
    uint8_t cmd[4 + 255];
    cmd[0] = HCI_COMMAND_PKT;
    cmd[1] = (uint8_t)(opcode & 0xFF);
    cmd[2] = (uint8_t)((opcode >> 8) & 0xFF);
    cmd[3] = plen;
    if (plen > 0 && params) {
        memcpy(cmd + 4, params, plen);
    }
    if (write_all(fd, cmd, (size_t)(4 + plen)) != 0) {
        fprintf(stderr, "[stpbt_vhci] mtk_init write 0x%04x failed: %s\n",
                opcode, strerror(errno));
        return -1;
    }

    uint8_t evt[260];
    struct pollfd pfd = { .fd = fd, .events = POLLIN, .revents = 0 };
    int pr = poll(&pfd, 1, 1500);
    if (pr <= 0) {
        fprintf(stderr, "[stpbt_vhci] mtk_init timeout waiting reply for 0x%04x\n", opcode);
        return -1;
    }
    ssize_t n = read(fd, evt, sizeof(evt));
    if (n >= 7 && evt[0] == HCI_EVENT_PKT && evt[1] == 0x0E) {
        uint8_t status = evt[6];
        fprintf(stderr, "[stpbt_vhci] mtk_init cmd 0x%04x -> status=0x%02x (len=%zd)\n",
                opcode, status, n);
        return (status == 0) ? 0 : -1;
    }
    fprintf(stderr, "[stpbt_vhci] mtk_init cmd 0x%04x -> evt len=%zd type=0x%02x\n",
            opcode, n, (n > 0) ? evt[0] : 0);
    return 0;
}

/*
 * Run MediaTek CONNAC (MT6785) GORM preload sequence from NVRAM BT_Addr (112 B)
 * before registering /dev/vhci so RF calibration, TX power, and real BD_ADDR are active.
 */
static void mtk_connac_init(int stpbt_fd, const char *nvram_path) {
    if (!nvram_path || !nvram_path[0]) {
        return;
    }
    int nfd = open(nvram_path, O_RDONLY);
    if (nfd < 0) {
        fprintf(stderr, "[stpbt_vhci] nvram %s not available (%s), skipping CONNAC init\n",
                nvram_path, strerror(errno));
        return;
    }
    uint8_t nv[112];
    ssize_t r = read(nfd, nv, sizeof(nv));
    close(nfd);
    if (r < 64) {
        fprintf(stderr, "[stpbt_vhci] nvram %s too short (%zd B), skipping\n",
                nvram_path, r);
        return;
    }

    /* 1. 0xFC1A: Set Local BD_ADDR (reverse NVRAM bytes for HCI LSB-first) */
    uint8_t bdaddr[6] = { nv[5], nv[4], nv[3], nv[2], nv[1], nv[0] };
    int nonzero = 0;
    for (int i = 0; i < 6; i++) nonzero |= bdaddr[i];
    if (nonzero) {
        mtk_send_hci_cmd(stpbt_fd, 0xFC1A, bdaddr, 6);
    }

    /* 2. 0xFC79: Set Radio (CONNAC 8-byte format: nv[12..17] + nv[36..37]) */
    uint8_t radio[8] = {
        nv[12], nv[13], nv[14], nv[15], nv[16], nv[17], nv[36], nv[37]
    };
    mtk_send_hci_cmd(stpbt_fd, 0xFC79, radio, 8);

    /* 3. 0xFC93: Set TX Power Offset (CONNAC 16-byte format: nv[27..29] + nv[38..50]) */
    uint8_t txpwr[16];
    memcpy(txpwr, nv + 27, 3);
    memcpy(txpwr + 3, nv + 38, 13);
    mtk_send_hci_cmd(stpbt_fd, 0xFC93, txpwr, 16);

    /* 4. 0xFC7A: Set Sleep Timeout (7 bytes: nv[18..24]) */
    mtk_send_hci_cmd(stpbt_fd, 0xFC7A, nv + 18, 7);

    /* 5. 0xFCC5: Set PIP (2 bytes: nv[51..52]) */
    mtk_send_hci_cmd(stpbt_fd, 0xFCC5, nv + 51, 2);

    /* 6. 0x0C03: HCI Reset to latch vendor config before BlueZ attaches */
    mtk_send_hci_cmd(stpbt_fd, 0x0C03, NULL, 0);
}

static int run_bridge_session(const char *stpbt_path, const char *vhci_path,
                              const char *nvram_path) {
    int stpbt_fd = -1;
    int vhci_fd = -1;
    int rc = -1;
    struct h4_parser parser;
    uint8_t rx_buf[RX_CHUNK_SZ];
    uint8_t vhci_buf[H4_MAX_FRAME];

    memset(&parser, 0, sizeof(parser));

    if (ensure_vhci_node(vhci_path) != 0) {
        goto out;
    }

    stpbt_fd = open(stpbt_path, O_RDWR | O_NOCTTY | O_NONBLOCK);
    if (stpbt_fd < 0) {
        fprintf(stderr, "[stpbt_vhci] open(%s) failed: %s\n",
                stpbt_path, strerror(errno));
        goto out;
    }

    mtk_connac_init(stpbt_fd, nvram_path);

    vhci_fd = open(vhci_path, O_RDWR | O_NONBLOCK);
    if (vhci_fd < 0) {
        fprintf(stderr, "[stpbt_vhci] open(%s) failed: %s\n",
                vhci_path, strerror(errno));
        goto out;
    }

    /*
     * Request creation of a primary Bluetooth HCI controller on /dev/vhci.
     * Kernel 4.14 hci_vhci.c expects EXACTLY 2 bytes: [HCI_VENDOR_PKT, HCI_PRIMARY].
     */
    uint8_t create_cmd[2] = { HCI_VENDOR_PKT, HCI_PRIMARY };
    if (write_vhci_packet(vhci_fd, create_cmd, sizeof(create_cmd)) != 0) {
        fprintf(stderr, "[stpbt_vhci] failed to send VHCI create cmd: %s\n",
                strerror(errno));
        goto out;
    }

    fprintf(stderr, "[stpbt_vhci] bridge active (%s <-> %s)\n",
            stpbt_path, vhci_path);

    while (!g_stop) {
        struct pollfd fds[2];
        fds[0].fd = stpbt_fd;
        fds[0].events = POLLIN;
        fds[0].revents = 0;

        fds[1].fd = vhci_fd;
        fds[1].events = POLLIN;
        fds[1].revents = 0;

        int pr = poll(fds, 2, 1000);
        if (pr < 0) {
            if (errno == EINTR) {
                continue;
            }
            fprintf(stderr, "[stpbt_vhci] poll failed: %s\n", strerror(errno));
            goto out;
        }
        if (pr == 0) {
            continue;
        }

        if (fds[0].revents & (POLLERR | POLLHUP | POLLNVAL)) {
            fprintf(stderr, "[stpbt_vhci] stpbt event 0x%x (reset/hangup)\n",
                    fds[0].revents);
            goto out;
        }
        if (fds[1].revents & (POLLERR | POLLHUP | POLLNVAL)) {
            fprintf(stderr, "[stpbt_vhci] vhci event 0x%x (reset/hangup)\n",
                    fds[1].revents);
            goto out;
        }

        /* Direction 1: /dev/stpbt -> H4 parser -> /dev/vhci */
        if (fds[0].revents & POLLIN) {
            for (;;) {
                ssize_t n = read(stpbt_fd, rx_buf, sizeof(rx_buf));
                if (n > 0) {
                    if (h4_feed(&parser, vhci_fd, rx_buf, (size_t)n) != 0) {
                        goto out;
                    }
                    continue;
                }
                if (n == 0) {
                    fprintf(stderr, "[stpbt_vhci] stpbt EOF\n");
                    goto out;
                }
                if (errno == EAGAIN || errno == EWOULDBLOCK) {
                    break;
                }
                if (errno == EINTR) {
                    continue;
                }
                fprintf(stderr, "[stpbt_vhci] stpbt read error: %s\n",
                        strerror(errno));
                goto out;
            }
        }

        /* Direction 2: /dev/vhci -> strict filter -> /dev/stpbt */
        if (fds[1].revents & POLLIN) {
            for (;;) {
                ssize_t n = read(vhci_fd, vhci_buf, sizeof(vhci_buf));
                if (n > 0) {
                    uint8_t type = vhci_buf[0];
                    if (type == HCI_VENDOR_PKT) {
                        if (n >= 4 && (vhci_buf[1] & 0x03) == HCI_PRIMARY) {
                            unsigned int dev_id =
                                (unsigned int)vhci_buf[2] |
                                ((unsigned int)vhci_buf[3] << 8);
                            fprintf(stderr,
                                    "[stpbt_vhci] vhci created controller id=%u (dropped 0xFF)\n",
                                    dev_id);
                        } else if (g_verbose) {
                            fprintf(stderr,
                                    "[stpbt_vhci] vhci->stpbt dropped vendor pkt len=%zd\n",
                                    n);
                        }
                        continue;
                    }
                    if (!h4_allowed_from_vhci(type)) {
                        fprintf(stderr,
                                "[stpbt_vhci] vhci->stpbt dropped disallowed type=0x%02x len=%zd\n",
                                type, n);
                        continue;
                    }
                    /*
                     * MT6785 CONNAC quirk: Read Local Supported Commands omits
                     * legacy LE command bits, causing kernel 4.14 to send
                     * LE Set Event Mask (0x2001) with bits 0..3 cleared
                     * (masking out LE Advertising Report & LE Conn Complete!).
                     * Force-enable bits 0..3 (0x0F) so BLE scan/connect work.
                     */
                    if (n == 12 && vhci_buf[0] == HCI_COMMAND_PKT &&
                        vhci_buf[1] == 0x01 && vhci_buf[2] == 0x20 &&
                        vhci_buf[3] == 0x08) {
                        uint8_t orig = vhci_buf[4];
                        vhci_buf[4] |= 0x0F;
                        fprintf(stderr,
                                "[stpbt_vhci] patched LE Set Event Mask byte0: 0x%02x -> 0x%02x\n",
                                orig, vhci_buf[4]);
                    }
                    if (g_verbose) {
                        fprintf(stderr, "[stpbt_vhci] vhci->stpbt len=%zd:", n);
                        for (ssize_t k = 0; k < n && k < 16; k++)
                            fprintf(stderr, " %02x", vhci_buf[k]);
                        fprintf(stderr, "\n");
                    }
                    if (write_all(stpbt_fd, vhci_buf, (size_t)n) != 0) {
                        fprintf(stderr, "[stpbt_vhci] stpbt write error: %s\n",
                                strerror(errno));
                        goto out;
                    }
                    continue;
                }
                if (n == 0) {
                    fprintf(stderr, "[stpbt_vhci] vhci EOF\n");
                    goto out;
                }
                if (errno == EAGAIN || errno == EWOULDBLOCK) {
                    break;
                }
                if (errno == EINTR) {
                    continue;
                }
                fprintf(stderr, "[stpbt_vhci] vhci read error: %s\n",
                        strerror(errno));
                goto out;
            }
        }
    }

    rc = 0;

out:
    if (vhci_fd >= 0) {
        close(vhci_fd);
    }
    if (stpbt_fd >= 0) {
        close(stpbt_fd);
    }
    return rc;
}

static void usage(const char *prog) {
    fprintf(stderr,
            "Usage: %s [--stpbt PATH] [--vhci PATH] [--nvram PATH] [--init-wait SEC] [--verbose]\n",
            prog);
}

int main(int argc, char **argv) {
    const char *stpbt_path = DEFAULT_STPBT_PATH;
    const char *vhci_path = DEFAULT_VHCI_PATH;
    const char *nvram_path = DEFAULT_NVRAM_PATH;
    int init_wait_sec = 30;

    for (int i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--stpbt") == 0 && i + 1 < argc) {
            stpbt_path = argv[++i];
        } else if (strcmp(argv[i], "--vhci") == 0 && i + 1 < argc) {
            vhci_path = argv[++i];
        } else if (strcmp(argv[i], "--nvram") == 0 && i + 1 < argc) {
            nvram_path = argv[++i];
        } else if (strcmp(argv[i], "--init-wait") == 0 && i + 1 < argc) {
            init_wait_sec = atoi(argv[++i]);
        } else if (strcmp(argv[i], "--verbose") == 0 || strcmp(argv[i], "-v") == 0) {
            g_verbose = 1;
        } else if (strcmp(argv[i], "--help") == 0 || strcmp(argv[i], "-h") == 0) {
            usage(argv[0]);
            return 0;
        } else {
            usage(argv[0]);
            return 2;
        }
    }

    signal(SIGINT, on_signal);
    signal(SIGTERM, on_signal);
    signal(SIGPIPE, SIG_IGN);

    /* Wait briefly for /dev/stpbt to appear during boot. */
    for (int w = 0; w < init_wait_sec * 2 && !g_stop; w++) {
        if (access(stpbt_path, R_OK | W_OK) == 0) {
            break;
        }
        sleep_ms(500);
    }

    int backoff_ms = 500;
    while (!g_stop) {
        int rc = run_bridge_session(stpbt_path, vhci_path, nvram_path);
        if (g_stop) {
            break;
        }
        fprintf(stderr, "[stpbt_vhci] session ended (rc=%d), reopening both fds in %d ms\n",
                rc, backoff_ms);
        sleep_ms(backoff_ms);
        if (backoff_ms < 2000) {
            backoff_ms += 500;
        }
    }

    fprintf(stderr, "[stpbt_vhci] exiting cleanly\n");
    return 0;
}
