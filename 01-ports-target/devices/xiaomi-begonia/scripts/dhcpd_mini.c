// Minimal DHCPv4 server untuk interface bridge dock0 (192.168.250.1/24).
// Memberikan IP 192.168.250.2, netmask 255.255.255.0, gateway 192.168.250.1,
// dan DNS 8.8.8.8 / 1.1.1.1 ke guest DockDroid (eth0).
#include <arpa/inet.h>
#include <errno.h>
#include <net/if.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>

#define DHCP_SERVER_PORT 67
#define DHCP_CLIENT_PORT 68
#define DHCP_MAGIC 0x63825363u

struct __attribute__((packed)) dhcp_pkt {
    uint8_t  op;      // 1=BOOTREQUEST, 2=BOOTREPLY
    uint8_t  htype;   // 1=Ethernet
    uint8_t  hlen;    // 6
    uint8_t  hops;
    uint32_t xid;
    uint16_t secs;
    uint16_t flags;
    uint32_t ciaddr;
    uint32_t yiaddr;
    uint32_t siaddr;
    uint32_t giaddr;
    uint8_t  chaddr[16];
    uint8_t  sname[64];
    uint8_t  file[128];
    uint32_t magic;
    uint8_t  opts[308];
};

static uint8_t find_msg_type(const uint8_t *opts, size_t len) {
    size_t i = 0;
    while (i < len) {
        uint8_t code = opts[i++];
        if (code == 0xff) break;
        if (code == 0x00) continue;
        if (i >= len) break;
        uint8_t olen = opts[i++];
        if (i + olen > len) break;
        if (code == 53 && olen == 1) return opts[i];
        i += olen;
    }
    return 0;
}

static size_t put_opt(uint8_t *o, size_t pos, uint8_t code, const void *val, uint8_t len) {
    o[pos++] = code;
    o[pos++] = len;
    if (len) memcpy(o + pos, val, len);
    return pos + len;
}

int main(int argc, char **argv) {
    const char *ifname = argc > 1 ? argv[1] : "dock0";
    uint32_t srv_ip   = inet_addr("192.168.250.1");
    uint32_t lease_ip = inet_addr("192.168.250.2");
    uint32_t mask_ip  = inet_addr("255.255.255.0");
    uint32_t dns_ips[2] = { inet_addr("8.8.8.8"), inet_addr("1.1.1.1") };
    uint32_t lease_s  = htonl(86400);

    int fd = socket(AF_INET, SOCK_DGRAM, 0);
    if (fd < 0) { perror("socket"); return 1; }
    int yes = 1;
    setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &yes, sizeof(yes));
    setsockopt(fd, SOL_SOCKET, SO_BROADCAST, &yes, sizeof(yes));
    if (setsockopt(fd, SOL_SOCKET, SO_BINDTODEVICE, ifname, strlen(ifname) + 1) < 0) {
        perror("SO_BINDTODEVICE");
    }

    struct sockaddr_in addr;
    memset(&addr, 0, sizeof(addr));
    addr.sin_family = AF_INET;
    addr.sin_port = htons(DHCP_SERVER_PORT);
    addr.sin_addr.s_addr = INADDR_ANY;
    if (bind(fd, (struct sockaddr *)&addr, sizeof(addr)) < 0) {
        perror("bind"); close(fd); return 1;
    }
    printf("dhcpd_mini: listening on %s (192.168.250.2, gw 192.168.250.1, dns 8.8.8.8/1.1.1.1)\n", ifname);
    fflush(stdout);

    struct dhcp_pkt req, rep;
    while (1) {
        struct sockaddr_in from;
        socklen_t flen = sizeof(from);
        ssize_t n = recvfrom(fd, &req, sizeof(req), 0, (struct sockaddr *)&from, &flen);
        if (n < 240 || req.op != 1 || ntohl(req.magic) != DHCP_MAGIC) continue;

        uint8_t mtype = find_msg_type(req.opts, (size_t)n - 240);
        uint8_t rtype = 0;
        if (mtype == 1) rtype = 2;      // DISCOVER -> OFFER
        else if (mtype == 3) rtype = 5; // REQUEST  -> ACK
        else continue;

        memset(&rep, 0, sizeof(rep));
        rep.op = 2;
        rep.htype = 1;
        rep.hlen = 6;
        rep.xid = req.xid;
        rep.flags = req.flags;
        rep.yiaddr = lease_ip;
        rep.siaddr = srv_ip;
        memcpy(rep.chaddr, req.chaddr, 16);
        rep.magic = htonl(DHCP_MAGIC);

        size_t pos = 0;
        pos = put_opt(rep.opts, pos, 53, &rtype, 1);        // Message Type
        pos = put_opt(rep.opts, pos, 54, &srv_ip, 4);       // Server ID
        pos = put_opt(rep.opts, pos, 51, &lease_s, 4);      // Lease Time
        pos = put_opt(rep.opts, pos, 1,  &mask_ip, 4);      // Subnet Mask
        pos = put_opt(rep.opts, pos, 3,  &srv_ip, 4);       // Router
        pos = put_opt(rep.opts, pos, 6,  dns_ips, 8);       // DNS Servers
        rep.opts[pos++] = 0xff;

        struct sockaddr_in dst;
        memset(&dst, 0, sizeof(dst));
        dst.sin_family = AF_INET;
        dst.sin_port = htons(DHCP_CLIENT_PORT);
        dst.sin_addr.s_addr = INADDR_BROADCAST;
        sendto(fd, &rep, 240 + pos, 0, (struct sockaddr *)&dst, sizeof(dst));
        printf("dhcpd_mini: msg=%u -> reply=%u xid=0x%08x\n", mtype, rtype, ntohl(req.xid));
        fflush(stdout);
    }
    close(fd);
    return 0;
}
