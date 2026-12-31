//! Jaringan container DockDroid tanpa skrip `ip`/`iptables` eksternal.
//!
//! Menggunakan raw `AF_NETLINK` (`NETLINK_ROUTE`) untuk membuat pasangan `veth`,
//! memindahkan sisi guest ke network namespace PID container, dan mengaktifkan
//! interface host/guest serta alamat IPv4 statis.
//!
//! Dirancang tanpa dependensi async/besar agar ukuran binary tetap kecil.

use std::net::Ipv4Addr;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetConfig {
    pub host_if: String,
    pub guest_if: String,
    pub host_ip: Ipv4Addr,
    pub guest_ip: Ipv4Addr,
    pub prefix_len: u8,
    pub mtu: u32,
}

impl Default for NetConfig {
    fn default() -> Self {
        Self {
            host_if: "dock0".into(),
            guest_if: "eth0".into(),
            host_ip: Ipv4Addr::new(192, 168, 250, 1),
            guest_ip: Ipv4Addr::new(192, 168, 250, 2),
            prefix_len: 24,
            mtu: 1500,
        }
    }
}

impl NetConfig {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.host_if.is_empty() || self.host_if.len() > 15 {
            return Err("nama interface host harus 1..=15 byte");
        }
        if self.guest_if.is_empty() || self.guest_if.len() > 15 {
            return Err("nama interface guest harus 1..=15 byte");
        }
        if self.prefix_len == 0 || self.prefix_len > 30 {
            return Err("prefix_len harus 1..=30");
        }
        if self.mtu < 576 {
            return Err("mtu minimal 576");
        }
        Ok(())
    }
}

/// Builder pesan `rtnetlink` sederhana dengan alignment 4-byte (`NLMSG_ALIGN`/`RTA_ALIGN`).
#[derive(Debug, Default, Clone)]
pub struct NlBuf {
    buf: Vec<u8>,
}

impl NlBuf {
    pub fn new(msg_type: u16, flags: u16, seq: u32) -> Self {
        let mut buf = Vec::with_capacity(64);
        buf.extend_from_slice(&0u32.to_ne_bytes()); // nlmsg_len (diisi saat finish)
        buf.extend_from_slice(&msg_type.to_ne_bytes());
        buf.extend_from_slice(&flags.to_ne_bytes());
        buf.extend_from_slice(&seq.to_ne_bytes());
        buf.extend_from_slice(&0u32.to_ne_bytes()); // nlmsg_pid
        Self { buf }
    }

    pub fn push_bytes(&mut self, bytes: &[u8]) {
        self.buf.extend_from_slice(bytes);
    }

    pub fn pad4(&mut self) {
        let rem = self.buf.len() % 4;
        if rem != 0 {
            self.buf.resize(self.buf.len() + (4 - rem), 0);
        }
    }

    /// Tambahkan `rtattr` dengan header `[len:u16][type:u16]` + payload + pad4.
    pub fn push_attr(&mut self, rta_type: u16, payload: &[u8]) {
        let len = (4 + payload.len()) as u16;
        self.buf.extend_from_slice(&len.to_ne_bytes());
        self.buf.extend_from_slice(&rta_type.to_ne_bytes());
        self.buf.extend_from_slice(payload);
        self.pad4();
    }

    pub fn push_attr_str(&mut self, rta_type: u16, s: &str) {
        let mut v = Vec::with_capacity(s.len() + 1);
        v.extend_from_slice(s.as_bytes());
        v.push(0);
        self.push_attr(rta_type, &v);
    }

    pub fn push_attr_u32(&mut self, rta_type: u16, val: u32) {
        self.push_attr(rta_type, &val.to_ne_bytes());
    }

    /// Mulai nested `rtattr` dan kembalikan offset untuk `end_nested`.
    pub fn begin_nested(&mut self, rta_type: u16) -> usize {
        let off = self.buf.len();
        self.buf.extend_from_slice(&0u16.to_ne_bytes());
        self.buf.extend_from_slice(&rta_type.to_ne_bytes());
        off
    }

    pub fn end_nested(&mut self, off: usize) {
        let len = (self.buf.len() - off) as u16;
        self.buf[off..off + 2].copy_from_slice(&len.to_ne_bytes());
        self.pad4();
    }

    pub fn finish(mut self) -> Vec<u8> {
        let len = self.buf.len() as u32;
        self.buf[0..4].copy_from_slice(&len.to_ne_bytes());
        self.buf
    }
}

// Konstanta rtnetlink Linux (RFC / linux/rtnetlink.h)
const RTM_NEWLINK: u16 = 16;
const RTM_NEWADDR: u16 = 20;
const RTM_NEWROUTE: u16 = 24;
const NLM_F_REQUEST: u16 = 0x01;
const NLM_F_ACK: u16 = 0x04;
const NLM_F_EXCL: u16 = 0x200;
const NLM_F_CREATE: u16 = 0x400;
const NLM_F_REPLACE: u16 = 0x100;

const IFLA_IFNAME: u16 = 3;
const IFLA_MTU: u16 = 4;
const IFLA_LINKINFO: u16 = 18;
const IFLA_NET_NS_PID: u16 = 19;
const IFLA_INFO_KIND: u16 = 1;
const IFLA_INFO_DATA: u16 = 2;
const VETH_INFO_PEER: u16 = 1;

const IFA_ADDRESS: u16 = 1;
const IFA_LOCAL: u16 = 2;

const RTA_GATEWAY: u16 = 5;
const RTA_OIF: u16 = 4;
#[cfg(any(target_os = "linux", test))]
const RT_TABLE_MAIN: u8 = 254;
const RTPROT_BOOT: u8 = 3;
const RT_SCOPE_UNIVERSE: u8 = 0;
const RTN_UNICAST: u8 = 1;

const IFF_UP: u32 = 1;

/// Bangun payload `ifinfomsg` (16 byte).
fn push_ifinfomsg(b: &mut NlBuf, family: u8, index: i32, flags: u32, change: u32) {
    b.push_bytes(&[family, 0, 0, 0]); // ifi_family, __ifi_pad, ifi_type
    b.push_bytes(&index.to_ne_bytes());
    b.push_bytes(&flags.to_ne_bytes());
    b.push_bytes(&change.to_ne_bytes());
}

/// Bangun pesan `RTM_NEWLINK` untuk membuat pasangan `veth` (`host_if` <-> `guest_if` di `guest_pid`).
pub fn build_create_veth_msg(cfg: &NetConfig, guest_pid: u32, seq: u32) -> Vec<u8> {
    let mut b = NlBuf::new(
        RTM_NEWLINK,
        NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL,
        seq,
    );
    push_ifinfomsg(&mut b, 0, 0, IFF_UP, IFF_UP);
    b.push_attr_str(IFLA_IFNAME, &cfg.host_if);
    b.push_attr_u32(IFLA_MTU, cfg.mtu);

    let linkinfo = b.begin_nested(IFLA_LINKINFO);
    b.push_attr_str(IFLA_INFO_KIND, "veth");
    let data = b.begin_nested(IFLA_INFO_DATA);
    let peer = b.begin_nested(VETH_INFO_PEER);
    push_ifinfomsg(&mut b, 0, 0, 0, 0);
    b.push_attr_str(IFLA_IFNAME, &cfg.guest_if);
    b.push_attr_u32(IFLA_MTU, cfg.mtu);
    b.push_attr_u32(IFLA_NET_NS_PID, guest_pid);
    b.end_nested(peer);
    b.end_nested(data);
    b.end_nested(linkinfo);
    b.finish()
}

/// Bangun pesan `RTM_NEWADDR` untuk menambahkan IPv4 pada interface `ifindex`.
pub fn build_add_ipv4_msg(ifindex: u32, ip: Ipv4Addr, prefix_len: u8, seq: u32) -> Vec<u8> {
    let mut b = NlBuf::new(RTM_NEWADDR, NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_EXCL, seq);
    // ifaddrmsg (8 byte): family, prefixlen, flags, scope, index
    b.push_bytes(&[2, prefix_len, 0, 0]); // AF_INET = 2
    b.push_bytes(&ifindex.to_ne_bytes());
    let oct = ip.octets();
    b.push_attr(IFA_LOCAL, &oct);
    b.push_attr(IFA_ADDRESS, &oct);
    b.finish()
}

/// Bangun pesan `RTM_NEWLINK` untuk menyalakan (`IFF_UP`) interface yang sudah ada (`ifindex`).
pub fn build_set_link_up_msg(ifindex: u32, seq: u32) -> Vec<u8> {
    let mut b = NlBuf::new(RTM_NEWLINK, NLM_F_REQUEST | NLM_F_ACK, seq);
    push_ifinfomsg(&mut b, 0, ifindex as i32, IFF_UP, IFF_UP);
    b.finish()
}

/// Bangun pesan `RTM_NEWROUTE` untuk memasang default route IPv4 (`default via gw dev ifindex`).
pub fn build_default_route_msg(ifindex: u32, gw: Ipv4Addr, table: u8, seq: u32) -> Vec<u8> {
    let mut b = NlBuf::new(
        RTM_NEWROUTE,
        NLM_F_REQUEST | NLM_F_ACK | NLM_F_CREATE | NLM_F_REPLACE,
        seq,
    );
    // rtmsg (12 byte): family, dst_len, src_len, tos, table, protocol, scope, type, flags(u32)
    b.push_bytes(&[2, 0, 0, 0, table, RTPROT_BOOT, RT_SCOPE_UNIVERSE, RTN_UNICAST]);
    b.push_bytes(&0u32.to_ne_bytes());
    b.push_attr(RTA_GATEWAY, &gw.octets());
    b.push_attr_u32(RTA_OIF, ifindex);
    b.finish()
}

/// Aktifkan IP forwarding host (`/proc/sys/net/ipv4/ip_forward`).
#[cfg(target_os = "linux")]
pub fn enable_ip_forward() -> std::io::Result<()> {
    std::fs::write("/proc/sys/net/ipv4/ip_forward", "1")
}

/// Buat pasangan `veth` ke netns `guest_pid` dan beri IP pada sisi host.
#[cfg(target_os = "linux")]
pub fn setup_veth(cfg: &NetConfig, guest_pid: u32) -> std::io::Result<()> {
    cfg.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    let sock = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_ROUTE) };
    if sock < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let res = (|| {
        let create = build_create_veth_msg(cfg, guest_pid, 1);
        nl_send_ack(sock, &create)?;
        let c_name = std::ffi::CString::new(cfg.host_if.as_str()).unwrap();
        let idx = unsafe { libc::if_nametoindex(c_name.as_ptr()) };
        if idx == 0 {
            return Err(std::io::Error::last_os_error());
        }
        let addr = build_add_ipv4_msg(idx, cfg.host_ip, cfg.prefix_len, 2);
        nl_send_ack(sock, &addr)?;
        let _ = enable_ip_forward();
        Ok(())
    })();
    unsafe { libc::close(sock) };
    res
}

/// Konfigurasi sisi guest (`eth0` UP + IPv4 statis + default route) lewat raw netlink tanpa `dnsmasq`/`ip`.
/// Wajib dipanggil dari dalam network namespace guest (atau setelah `setns` net).
#[cfg(target_os = "linux")]
pub fn setup_guest_net(cfg: &NetConfig) -> std::io::Result<()> {
    cfg.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    let sock = unsafe { libc::socket(libc::AF_NETLINK, libc::SOCK_RAW | libc::SOCK_CLOEXEC, libc::NETLINK_ROUTE) };
    if sock < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let res = (|| {
        let c_name = std::ffi::CString::new(cfg.guest_if.as_str()).unwrap();
        let idx = unsafe { libc::if_nametoindex(c_name.as_ptr()) };
        if idx == 0 {
            return Err(std::io::Error::last_os_error());
        }
        nl_send_ack(sock, &build_set_link_up_msg(idx, 1))?;
        let _ = nl_send_ack(sock, &build_add_ipv4_msg(idx, cfg.guest_ip, cfg.prefix_len, 2));
        nl_send_ack(sock, &build_default_route_msg(idx, cfg.host_ip, RT_TABLE_MAIN, 3))?;
        Ok(())
    })();
    unsafe { libc::close(sock) };
    res
}

#[cfg(target_os = "linux")]
fn nl_send_ack(sock: libc::c_int, msg: &[u8]) -> std::io::Result<()> {
    let sent = unsafe { libc::send(sock, msg.as_ptr() as *const libc::c_void, msg.len(), 0) };
    if sent < 0 {
        return Err(std::io::Error::last_os_error());
    }
    let mut resp = [0u8; 256];
    let n = unsafe { libc::recv(sock, resp.as_mut_ptr() as *mut libc::c_void, resp.len(), 0) };
    if n < 20 {
        return Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "netlink ack pendek"));
    }
    let err = i32::from_ne_bytes([resp[16], resp[17], resp[18], resp[19]]);
    if err != 0 {
        return Err(std::io::Error::from_raw_os_error(-err));
    }
    Ok(())
}

#[cfg(not(target_os = "linux"))]
pub fn setup_veth(cfg: &NetConfig, _guest_pid: u32) -> std::io::Result<()> {
    cfg.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "netlink hanya tersedia di Linux"))
}

#[cfg(not(target_os = "linux"))]
pub fn setup_guest_net(cfg: &NetConfig) -> std::io::Result<()> {
    cfg.validate().map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, e))?;
    Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "netlink hanya tersedia di Linux"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_valid() {
        let cfg = NetConfig::default();
        assert!(cfg.validate().is_ok());
    }

    #[test]
    fn rejects_bad_ifname_and_prefix() {
        let mut cfg = NetConfig::default();
        cfg.host_if = "interface_name_too_long".into();
        assert!(cfg.validate().is_err());
        cfg.host_if = "dock0".into();
        cfg.prefix_len = 32;
        assert!(cfg.validate().is_err());
    }

    #[test]
    fn builds_aligned_veth_and_addr_messages() {
        let cfg = NetConfig::default();
        let veth = build_create_veth_msg(&cfg, 1234, 1);
        let declared = u32::from_ne_bytes([veth[0], veth[1], veth[2], veth[3]]) as usize;
        assert_eq!(declared, veth.len());
        assert_eq!(veth.len() % 4, 0);

        let addr = build_add_ipv4_msg(7, cfg.host_ip, cfg.prefix_len, 2);
        let alen = u32::from_ne_bytes([addr[0], addr[1], addr[2], addr[3]]) as usize;
        assert_eq!(alen, addr.len());
        assert_eq!(addr.len() % 4, 0);

        let up = build_set_link_up_msg(7, 3);
        let ulen = u32::from_ne_bytes([up[0], up[1], up[2], up[3]]) as usize;
        assert_eq!(ulen, up.len());
        assert_eq!(up.len() % 4, 0);

        let rt = build_default_route_msg(7, cfg.host_ip, RT_TABLE_MAIN, 4);
        let rlen = u32::from_ne_bytes([rt[0], rt[1], rt[2], rt[3]]) as usize;
        assert_eq!(rlen, rt.len());
        assert_eq!(rt.len() % 4, 0);
    }
}
