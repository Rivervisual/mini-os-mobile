// Minimal Android /dev/socket/property_service stub untuk menjalankan
// /vendor/bin/wmt_launcher asli tanpa menjalankan Android init penuh.
// Mendukung protokol lama (PROP_MSG_SETPROP=1) dan baru (PROP_MSG_SETPROP2=0x20001).
#include <errno.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/un.h>
#include <unistd.h>

#define PROP_MSG_SETPROP  1u
#define PROP_MSG_SETPROP2 0x00020001u
#define SOCK_PATH "/dev/socket/property_service"

static int read_exact(int fd, void *buf, size_t len) {
    uint8_t *p = (uint8_t *)buf;
    size_t got = 0;
    while (got < len) {
        ssize_t n = recv(fd, p + got, len - got, 0);
        if (n <= 0) return -1;
        got += (size_t)n;
    }
    return 0;
}

static void handle_client(int cfd) {
    uint32_t cmd = 0;
    if (read_exact(cfd, &cmd, sizeof(cmd)) < 0) {
        close(cfd);
        return;
    }
    if (cmd == PROP_MSG_SETPROP) {
        char name[33] = {0};
        char val[93] = {0};
        if (read_exact(cfd, name, 32) == 0 && read_exact(cfd, val, 92) == 0) {
            printf("prop_stub: SETPROP '%s'='%s'\n", name, val);
            fflush(stdout);
        }
    } else if (cmd == PROP_MSG_SETPROP2) {
        uint32_t nlen = 0, vlen = 0;
        if (read_exact(cfd, &nlen, 4) == 0 && nlen < 256) {
            char name[256] = {0};
            if (read_exact(cfd, name, nlen) == 0 &&
                read_exact(cfd, &vlen, 4) == 0 && vlen < 512) {
                char val[512] = {0};
                if (read_exact(cfd, val, vlen) == 0) {
                    printf("prop_stub: SETPROP2 '%s'='%s'\n", name, val);
                    fflush(stdout);
                    uint32_t status = 0; // PROP_SUCCESS
                    send(cfd, &status, sizeof(status), 0);
                }
            }
        }
    } else {
        printf("prop_stub: unknown cmd=0x%x\n", cmd);
        fflush(stdout);
    }
    close(cfd);
}

int main(int argc, char **argv) {
    const char *path = argc > 1 ? argv[1] : SOCK_PATH;
    mkdir("/dev/socket", 0755);
    unlink(path);

    int sfd = socket(AF_UNIX, SOCK_STREAM, 0);
    if (sfd < 0) {
        perror("prop_stub: socket");
        return 1;
    }
    struct sockaddr_un addr;
    memset(&addr, 0, sizeof(addr));
    addr.sun_family = AF_UNIX;
    strncpy(addr.sun_path, path, sizeof(addr.sun_path) - 1);
    if (bind(sfd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        perror("prop_stub: bind");
        close(sfd);
        return 1;
    }
    chmod(path, 0666);
    if (listen(sfd, 16) < 0) {
        perror("prop_stub: listen");
        close(sfd);
        return 1;
    }
    printf("prop_stub: listening on %s\n", path);
    fflush(stdout);

    while (1) {
        int cfd = accept(sfd, NULL, NULL);
        if (cfd < 0) {
            if (errno == EINTR) continue;
            perror("prop_stub: accept");
            break;
        }
        handle_client(cfd);
    }
    close(sfd);
    return 0;
}
