//! Klien pure-Rust Qualcomm `AF_QIPCRTR` / QMI `SNS_SMGR` untuk Sensor Hub (ADSP).
//!
//! Referensi protokol terverifikasi pada Redmi 3S (`land`, MSM8937, kernel 4.19):
//! `01-ports-target/devices/mi8937/sensors-qrtr-notes.md`.

use crate::sensor::{SensorSnapshot, Vec3};

pub const AF_QIPCRTR: i32 = 42;
pub const SOCK_DGRAM: i32 = 2;
pub const SOL_SOCKET: i32 = 1;
pub const SO_RCVTIMEO: i32 = 20;

pub const QRTR_PORT_CTRL: u32 = 0xffff_fffe;
pub const QRTR_TYPE_NEW_SERVER: u32 = 4;
pub const QRTR_TYPE_DEL_SERVER: u32 = 5;
pub const QRTR_TYPE_NEW_LOOKUP: u32 = 10;

pub const SNS_SMGR_SVC_ID: u32 = 0x0100;
pub const SNS_SMGR_NODE_ADSP: u32 = 5;

pub const SENSOR_ID_ACCEL: u8 = 0;
pub const SENSOR_ID_GYRO: u8 = 10;
pub const SENSOR_ID_MAG: u8 = 20;
pub const SENSOR_ID_PROX_LIGHT: u8 = 40;

pub const QMI_CNTL_REQ: u8 = 0x00;
pub const QMI_CNTL_RESP: u8 = 0x02;
pub const QMI_CNTL_IND: u8 = 0x04;

pub const MSG_ALL_SENSOR_INFO: u16 = 0x0005;
pub const MSG_SINGLE_SENSOR_INFO: u16 = 0x0006;
pub const MSG_REPORT_REQ: u16 = 0x0021;
pub const MSG_REPORT_IND: u16 = 0x0022;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SockAddrQrtr {
    pub sq_family: u16,
    pub sq_node: u32,
    pub sq_port: u32,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct QrtrCtrlPkt {
    pub cmd: u32,
    pub a: u32,
    pub b: u32,
    pub c: u32,
    pub d: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QmiHeader {
    pub cntl_flag: u8,
    pub txn_id: u16,
    pub msg_id: u16,
    pub msg_len: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmgrSensorEntry {
    pub sensor_id: u8,
    pub short_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmgrSensorDetail {
    pub sensor_id: u8,
    pub data_type: u8,
    pub name: String,
    pub vendor: String,
    pub version: u32,
    pub max_sample_rate_hz: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SmgrReportItem {
    pub sensor_id: u8,
    pub data_type: u8,
    pub data_q16: [i32; 3],
    pub timestamp: u32,
    pub flags: u8,
    pub quality: u8,
    pub sensitivity: u8,
}

impl SmgrReportItem {
    /// Konversi nilai Q16.16 fixed-point ke `Vec3` (`f32`).
    pub fn as_vec3(&self) -> Vec3 {
        const SCALE: f32 = 1.0 / 65536.0;
        Vec3 {
            x: self.data_q16[0] as f32 * SCALE,
            y: self.data_q16[1] as f32 * SCALE,
            z: self.data_q16[2] as f32 * SCALE,
        }
    }
}

/// Enkode paket QMI request (header 7 byte LE + payload TLV).
pub fn encode_qmi_req(txn_id: u16, msg_id: u16, payload: &[u8]) -> Vec<u8> {
    let mut pkt = Vec::with_capacity(7 + payload.len());
    pkt.push(QMI_CNTL_REQ);
    pkt.extend_from_slice(&txn_id.to_le_bytes());
    pkt.extend_from_slice(&msg_id.to_le_bytes());
    pkt.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    pkt.extend_from_slice(payload);
    pkt
}

/// Parse header QMI 7 byte dan kembalikan sisa payload TLV.
pub fn parse_qmi_header(buf: &[u8]) -> Option<(QmiHeader, &[u8])> {
    if buf.len() < 7 {
        return None;
    }
    let header = QmiHeader {
        cntl_flag: buf[0],
        txn_id: u16::from_le_bytes([buf[1], buf[2]]),
        msg_id: u16::from_le_bytes([buf[3], buf[4]]),
        msg_len: u16::from_le_bytes([buf[5], buf[6]]),
    };
    let end = 7usize.checked_add(header.msg_len as usize)?;
    if buf.len() < end {
        return None;
    }
    Some((header, &buf[7..end]))
}

/// Parse daftar TLV `[type: u8][len: u16 LE][value: len]`.
pub fn parse_tlvs(data: &[u8]) -> Vec<(u8, &[u8])> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        let t = data[i];
        let l = u16::from_le_bytes([data[i + 1], data[i + 2]]) as usize;
        i += 3;
        if i + l > data.len() {
            break;
        }
        out.push((t, &data[i..i + l]));
        i += l;
    }
    out
}

/// Parse respons `SNS_SMGR_ALL_SENSOR_INFO_REQ_V01` (`0x0005`).
pub fn parse_all_sensor_info(resp: &[u8]) -> Option<Vec<SmgrSensorEntry>> {
    let (hdr, payload) = parse_qmi_header(resp)?;
    if hdr.cntl_flag != QMI_CNTL_RESP || hdr.msg_id != MSG_ALL_SENSOR_INFO {
        return None;
    }
    let mut entries = Vec::new();
    for (t, v) in parse_tlvs(payload) {
        if t == 0x02 && v.len() >= 2 && (v[0] != 0 || v[1] != 0) {
            return None;
        }
        if t == 0x03 && !v.is_empty() {
            let count = v[0] as usize;
            let mut off = 1;
            for _ in 0..count {
                if off + 2 > v.len() {
                    break;
                }
                let sensor_id = v[off];
                let slen = v[off + 1] as usize;
                off += 2;
                if off + slen > v.len() {
                    break;
                }
                let short_name = String::from_utf8_lossy(&v[off..off + slen]).into_owned();
                off += slen;
                entries.push(SmgrSensorEntry {
                    sensor_id,
                    short_name,
                });
            }
        }
    }
    Some(entries)
}

/// Enkode `SNS_SMGR_SINGLE_SENSOR_INFO_REQ_V01` (`0x0006`).
pub fn encode_single_sensor_info_req(txn_id: u16, sensor_id: u8) -> Vec<u8> {
    let payload = [0x01u8, 0x01, 0x00, sensor_id];
    encode_qmi_req(txn_id, MSG_SINGLE_SENSOR_INFO, &payload)
}

/// Parse respons `SNS_SMGR_SINGLE_SENSOR_INFO_REQ_V01` (`0x0006`).
pub fn parse_single_sensor_info(resp: &[u8]) -> Option<Vec<SmgrSensorDetail>> {
    let (hdr, payload) = parse_qmi_header(resp)?;
    if hdr.cntl_flag != QMI_CNTL_RESP || hdr.msg_id != MSG_SINGLE_SENSOR_INFO {
        return None;
    }
    let mut details = Vec::new();
    for (t, v) in parse_tlvs(payload) {
        if t == 0x02 && v.len() >= 2 && (v[0] != 0 || v[1] != 0) {
            return None;
        }
        if t == 0x03 && !v.is_empty() {
            let count = v[0] as usize;
            let mut off = 1;
            for _ in 0..count {
                if off + 3 > v.len() {
                    break;
                }
                let sensor_id = v[off];
                let data_type = v[off + 1];
                let nlen = v[off + 2] as usize;
                off += 3;
                if off + nlen + 1 > v.len() {
                    break;
                }
                let name = String::from_utf8_lossy(&v[off..off + nlen]).into_owned();
                off += nlen;
                let vlen = v[off] as usize;
                off += 1;
                if off + vlen > v.len() {
                    break;
                }
                let vendor = String::from_utf8_lossy(&v[off..off + vlen]).into_owned();
                off += vlen;
                let (version, max_sample_rate_hz) = if off + 6 <= v.len() {
                    (
                        u32::from_le_bytes([v[off], v[off + 1], v[off + 2], v[off + 3]]),
                        u16::from_le_bytes([v[off + 4], v[off + 5]]),
                    )
                } else {
                    (0, 0)
                };
                off += 21.min(v.len().saturating_sub(off));
                details.push(SmgrSensorDetail {
                    sensor_id,
                    data_type,
                    name,
                    vendor,
                    version,
                    max_sample_rate_hz,
                });
            }
        }
    }
    Some(details)
}

fn push_tlv(dst: &mut Vec<u8>, tag: u8, val: &[u8]) {
    dst.push(tag);
    dst.extend_from_slice(&(val.len() as u16).to_le_bytes());
    dst.extend_from_slice(val);
}

/// Enkode `SNS_SMGR_BUFFERING_REQ_V01` (`0x0021`) untuk `ADD` atau `DELETE`.
/// Layout terverifikasi live pada Redmi 3S (`land`, MSM8937 — exact 19.7 ms / 50.7 Hz, `len=51`, 0 batching):
/// - TLV `0x01`: `report_id: u8`
/// - TLV `0x02`: `action: u8` (`1` = ADD, `2` = DELETE)
/// - TLV `0x03`: `report_rate_q16: u32 LE` (`rate_hz << 16`, laju flush indikasi `0x0022` dalam Q16.16 Hz)
/// - TLV `0x04`: `[count: u8]` diikuti item 8 byte:
///   `[sensor_id, data_type, decimation(=0), calibration(=1), sample_rate_hz(u16 LE), quality(u16 LE)]`
pub fn encode_report_req(
    txn_id: u16,
    report_id: u8,
    add: bool,
    rate_hz: u32,
    items: &[(u8, u8)],
) -> Vec<u8> {
    let mut payload = Vec::new();
    push_tlv(&mut payload, 0x01, &[report_id]);
    push_tlv(&mut payload, 0x02, &[if add { 1 } else { 2 }]);
    if add {
        let rate_clamped = rate_hz.clamp(1, 200);
        let report_rate_q16 = rate_clamped << 16;
        push_tlv(&mut payload, 0x03, &report_rate_q16.to_le_bytes());
        if !items.is_empty() {
            let sr = rate_clamped as u16;
            let mut iv = Vec::with_capacity(1 + items.len() * 8);
            iv.push(items.len() as u8);
            for &(sensor_id, data_type) in items {
                iv.push(sensor_id);
                iv.push(data_type);
                iv.push(0); // Decimation = default
                iv.push(1); // Calibration = 1 (terkalibrasi)
                iv.extend_from_slice(&sr.to_le_bytes()); // SamplingRate (Hz)
                iv.extend_from_slice(&0u16.to_le_bytes()); // SampleQuality
            }
            push_tlv(&mut payload, 0x04, &iv);
        }
    }
    encode_qmi_req(txn_id, MSG_REPORT_REQ, &payload)
}

/// Parse indikasi `SNS_SMGR_REPORT_IND_V01` (`0x0022`).
/// Layout terverifikasi pada Redmi 3S (`land`, MSM8937):
/// - TLV `0x01` (1 B): `report_id: u8`
/// - TLV `0x02` (`1 + 12*N` B): `[count: u8]` + header 12 byte (`sensor_id`, `data_type`, ..., `timestamp`)
/// - TLV `0x03` (`1 + 16*N` B): `[count: u8]` + data 16 byte (`x, y, z: i32 LE` Q16.16 + 4 B flags)
/// - TLV `0x10` (1 B): `status: u8`
///
/// Mengembalikan `(report_id, status, items)`.
pub fn parse_report_ind(ind: &[u8]) -> Option<(u8, u8, Vec<SmgrReportItem>)> {
    let (hdr, payload) = parse_qmi_header(ind)?;
    if hdr.cntl_flag != QMI_CNTL_IND || hdr.msg_id != MSG_REPORT_IND {
        return None;
    }
    let mut report_id = 0u8;
    let mut status = 0u8;
    let mut headers: Vec<(u8, u8, u8, u8, u32, u8)> = Vec::new();
    let mut samples: Vec<[i32; 3]> = Vec::new();
    for (t, v) in parse_tlvs(payload) {
        match t {
            0x01 if !v.is_empty() => report_id = v[0],
            0x02 if !v.is_empty() => {
                let count = v[0] as usize;
                let mut off = 1;
                const HDR_LEN: usize = 12;
                for _ in 0..count {
                    if off + HDR_LEN > v.len() {
                        break;
                    }
                    let sensor_id = v[off];
                    let data_type = v[off + 1];
                    let quality = v[off + 2];
                    let flags = v[off + 3];
                    let timestamp =
                        u32::from_le_bytes([v[off + 4], v[off + 5], v[off + 6], v[off + 7]]);
                    let sensitivity = v[off + 8];
                    off += HDR_LEN;
                    headers.push((sensor_id, data_type, quality, flags, timestamp, sensitivity));
                }
            }
            0x03 if !v.is_empty() => {
                let count = v[0] as usize;
                let mut off = 1;
                const DATA_LEN: usize = 16;
                for _ in 0..count {
                    if off + DATA_LEN > v.len() {
                        break;
                    }
                    let x = i32::from_le_bytes([v[off], v[off + 1], v[off + 2], v[off + 3]]);
                    let y = i32::from_le_bytes([v[off + 4], v[off + 5], v[off + 6], v[off + 7]]);
                    let z = i32::from_le_bytes([v[off + 8], v[off + 9], v[off + 10], v[off + 11]]);
                    off += DATA_LEN;
                    samples.push([x, y, z]);
                }
            }
            0x10 if !v.is_empty() => status = v[0],
            _ => {}
        }
    }
    let count = headers.len().min(samples.len());
    let mut items = Vec::with_capacity(count);
    for i in 0..count {
        let (sensor_id, data_type, quality, flags, timestamp, sensitivity) = headers[i];
        items.push(SmgrReportItem {
            sensor_id,
            data_type,
            data_q16: samples[i],
            timestamp,
            flags,
            quality,
            sensitivity,
        });
    }
    Some((report_id, status, items))
}

/// Terapkan item laporan `SNS_SMGR` ke `SensorSnapshot`.
pub fn apply_report_items(snap: &mut SensorSnapshot, items: &[SmgrReportItem]) {
    for item in items {
        let v = item.as_vec3();
        match (item.sensor_id, item.data_type) {
            (SENSOR_ID_ACCEL, _) => snap.accel = Some(v),
            (SENSOR_ID_GYRO, _) => snap.gyro = Some(v),
            (SENSOR_ID_MAG, _) => snap.mag = Some(v),
            (SENSOR_ID_PROX_LIGHT, 0) => snap.proximity = Some(v.x),
            (SENSOR_ID_PROX_LIGHT, 1) => snap.light_lux = Some(v.x),
            _ => {}
        }
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use std::mem;
    use std::ptr;

    #[repr(C)]
    struct Timeval {
        tv_sec: i64,
        tv_usec: i64,
    }

    extern "C" {
        fn socket(domain: i32, ty: i32, proto: i32) -> i32;
        fn getsockname(fd: i32, addr: *mut SockAddrQrtr, len: *mut u32) -> i32;
        fn sendto(
            fd: i32,
            buf: *const u8,
            len: usize,
            flags: i32,
            addr: *const SockAddrQrtr,
            addrlen: u32,
        ) -> isize;
        fn recvfrom(
            fd: i32,
            buf: *mut u8,
            len: usize,
            flags: i32,
            addr: *mut SockAddrQrtr,
            addrlen: *mut u32,
        ) -> isize;
        fn setsockopt(fd: i32, level: i32, optname: i32, optval: *const Timeval, optlen: u32) -> i32;
        fn close(fd: i32) -> i32;
    }

    struct QrtrSock(i32);

    impl QrtrSock {
        fn open(timeout_ms: u64) -> Option<Self> {
            let fd = unsafe { socket(AF_QIPCRTR, SOCK_DGRAM, 0) };
            if fd < 0 {
                return None;
            }
            let tv = Timeval {
                tv_sec: (timeout_ms / 1000) as i64,
                tv_usec: ((timeout_ms % 1000) * 1000) as i64,
            };
            unsafe {
                setsockopt(fd, SOL_SOCKET, SO_RCVTIMEO, &tv, mem::size_of::<Timeval>() as u32);
            }
            Some(Self(fd))
        }

        fn local_addr(&self) -> Option<SockAddrQrtr> {
            let mut local = SockAddrQrtr::default();
            let mut len = mem::size_of::<SockAddrQrtr>() as u32;
            if unsafe { getsockname(self.0, &mut local, &mut len) } < 0 {
                return None;
            }
            Some(local)
        }

        fn send_to(&self, addr: &SockAddrQrtr, data: &[u8]) -> bool {
            let n = unsafe {
                sendto(
                    self.0,
                    data.as_ptr(),
                    data.len(),
                    0,
                    addr,
                    mem::size_of::<SockAddrQrtr>() as u32,
                )
            };
            n == data.len() as isize
        }

        fn recv(&self, buf: &mut [u8]) -> Option<usize> {
            let mut from = SockAddrQrtr::default();
            let mut flen = mem::size_of::<SockAddrQrtr>() as u32;
            let n = unsafe { recvfrom(self.0, buf.as_mut_ptr(), buf.len(), 0, &mut from, &mut flen) };
            if n < 0 { None } else { Some(n as usize) }
        }
    }

    impl Drop for QrtrSock {
        fn drop(&mut self) {
            unsafe {
                close(self.0);
            }
        }
    }

    pub fn qrtr_smgr_port() -> Option<(u32, u32)> {
        let sock = QrtrSock::open(150)?;
        let local = sock.local_addr()?;
        let ctrl = SockAddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: local.sq_node,
            sq_port: QRTR_PORT_CTRL,
        };
        let pkt = QrtrCtrlPkt {
            cmd: QRTR_TYPE_NEW_LOOKUP,
            a: SNS_SMGR_SVC_ID,
            ..Default::default()
        };
        let pkt_bytes = unsafe {
            std::slice::from_raw_parts(&pkt as *const _ as *const u8, mem::size_of::<QrtrCtrlPkt>())
        };
        if !sock.send_to(&ctrl, pkt_bytes) {
            return None;
        }
        let mut fallback = None;
        let mut buf = [0u8; 512];
        while let Some(n) = sock.recv(&mut buf) {
            if n < mem::size_of::<QrtrCtrlPkt>() {
                continue;
            }
            let r = unsafe { ptr::read_unaligned(buf.as_ptr() as *const QrtrCtrlPkt) };
            if r.cmd == QRTR_TYPE_NEW_SERVER {
                if r.a == 0 && r.b == 0 && r.c == 0 && r.d == 0 {
                    break;
                }
                if r.a == SNS_SMGR_SVC_ID {
                    if r.c == SNS_SMGR_NODE_ADSP {
                        return Some((r.c, r.d));
                    }
                    fallback = Some((r.c, r.d));
                }
            }
        }
        fallback
    }

    pub fn query_all_sensors(node: u32, port: u32) -> Option<Vec<SmgrSensorEntry>> {
        let sock = QrtrSock::open(200)?;
        let smgr = SockAddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: node,
            sq_port: port,
        };
        let req = encode_qmi_req(1, MSG_ALL_SENSOR_INFO, &[]);
        if !sock.send_to(&smgr, &req) {
            return None;
        }
        let mut buf = [0u8; 4096];
        let n = sock.recv(&mut buf)?;
        parse_all_sensor_info(&buf[..n])
    }

    pub fn query_sensor_detail(
        node: u32,
        port: u32,
        sensor_id: u8,
    ) -> Option<Vec<SmgrSensorDetail>> {
        let sock = QrtrSock::open(200)?;
        let smgr = SockAddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: node,
            sq_port: port,
        };
        let req = encode_single_sensor_info_req(2, sensor_id);
        if !sock.send_to(&smgr, &req) {
            return None;
        }
        let mut buf = [0u8; 4096];
        let n = sock.recv(&mut buf)?;
        parse_single_sensor_info(&buf[..n])
    }

    pub fn has_smgr_sensors() -> bool {
        let Some((node, port)) = qrtr_smgr_port() else {
            return false;
        };
        query_all_sensors(node, port)
            .map(|list| !list.is_empty())
            .unwrap_or(false)
    }

    pub fn read_qrtr_snapshot() -> Option<SensorSnapshot> {
        let (node, port) = qrtr_smgr_port()?;
        let sock = QrtrSock::open(250)?;
        let smgr = SockAddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: node,
            sq_port: port,
        };
        // Pada Redmi 3S (`land`), setiap sensor dikirim dengan ReportId terpisah
        // agar ADSP segera mengirim indikasi 0x0022.
        let reqs: [(u8, u8, u8, u32); 5] = [
            (1, SENSOR_ID_ACCEL, 0, 10),
            (2, SENSOR_ID_GYRO, 0, 10),
            (3, SENSOR_ID_MAG, 0, 10),
            (4, SENSOR_ID_PROX_LIGHT, 0, 5),
            (5, SENSOR_ID_PROX_LIGHT, 1, 5),
        ];
        for (i, &(rid, sid, dt, rate)) in reqs.iter().enumerate() {
            let add_req = encode_report_req(i as u16 + 1, rid, true, rate, &[(sid, dt)]);
            let _ = sock.send_to(&smgr, &add_req);
        }

        let mut snap = SensorSnapshot::default();
        let mut seen = [false; 5];
        let mut got = 0usize;
        let mut buf = [0u8; 4096];
        for _ in 0..16 {
            if got == reqs.len() {
                break;
            }
            let Some(n) = sock.recv(&mut buf) else {
                break;
            };
            if let Some((rid, _status, rep_items)) = parse_report_ind(&buf[..n]) {
                let idx = rid.wrapping_sub(1) as usize;
                if idx < reqs.len() && !seen[idx] && !rep_items.is_empty() {
                    apply_report_items(&mut snap, &rep_items);
                    seen[idx] = true;
                    got += 1;
                }
            }
        }

        for (i, &(rid, _, _, _)) in reqs.iter().enumerate() {
            let del_req = encode_report_req(100 + i as u16, rid, false, 0, &[]);
            let _ = sock.send_to(&smgr, &del_req);
        }

        (got > 0).then_some(snap)
    }

    /// Streaming persisten `ACCEL` + `GYRO` pada satu socket `AF_QIPCRTR` (tanpa churn ADD/DELETE).
    /// Berhenti rapi ketika `on_sample` mengembalikan `false`.
    pub fn stream_accel_gyro(
        rate_hz: u32,
        mut on_sample: impl FnMut(Option<Vec3>, Option<Vec3>) -> bool,
    ) -> bool {
        let Some((node, port)) = qrtr_smgr_port() else {
            return false;
        };
        let Some(sock) = QrtrSock::open(250) else {
            return false;
        };
        let smgr = SockAddrQrtr {
            sq_family: AF_QIPCRTR as u16,
            sq_node: node,
            sq_port: port,
        };
        let add_a = encode_report_req(1, 1, true, rate_hz, &[(SENSOR_ID_ACCEL, 0)]);
        let add_g = encode_report_req(2, 2, true, rate_hz, &[(SENSOR_ID_GYRO, 0)]);
        if !sock.send_to(&smgr, &add_a) {
            return false;
        }
        let _ = sock.send_to(&smgr, &add_g);

        let mut buf = [0u8; 4096];
        let mut misses = 0u32;
        while misses < 12 {
            let Some(n) = sock.recv(&mut buf) else {
                misses += 1;
                if !on_sample(None, None) {
                    break;
                }
                continue;
            };
            misses = 0;
            if let Some((_rid, _status, rep_items)) = parse_report_ind(&buf[..n]) {
                let mut accel = None;
                let mut gyro = None;
                for item in rep_items {
                    match item.sensor_id {
                        SENSOR_ID_ACCEL => accel = Some(item.as_vec3()),
                        SENSOR_ID_GYRO => gyro = Some(item.as_vec3()),
                        _ => {}
                    }
                }
                if (accel.is_some() || gyro.is_some()) && !on_sample(accel, gyro) {
                    break;
                }
            } else if !on_sample(None, None) {
                break;
            }
        }

        let del_a = encode_report_req(101, 1, false, 0, &[]);
        let del_g = encode_report_req(102, 2, false, 0, &[]);
        let _ = sock.send_to(&smgr, &del_a);
        let _ = sock.send_to(&smgr, &del_g);
        true
    }
}

/// Temukan `(node, port)` untuk layanan `SNS_SMGR` (`0x0100`) melalui QRTR.
pub fn qrtr_smgr_port() -> Option<(u32, u32)> {
    #[cfg(target_os = "linux")]
    {
        linux::qrtr_smgr_port()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Ambil daftar sensor fisik dari `SNS_SMGR` (`0x0005`).
pub fn query_all_sensors(node: u32, port: u32) -> Option<Vec<SmgrSensorEntry>> {
    #[cfg(target_os = "linux")]
    {
        linux::query_all_sensors(node, port)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (node, port);
        None
    }
}

/// Ambil detail sensor tunggal dari `SNS_SMGR` (`0x0006`).
pub fn query_sensor_detail(node: u32, port: u32, sensor_id: u8) -> Option<Vec<SmgrSensorDetail>> {
    #[cfg(target_os = "linux")]
    {
        linux::query_sensor_detail(node, port, sensor_id)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (node, port, sensor_id);
        None
    }
}

/// Cek cepat apakah ADSP `SNS_SMGR` merespons dan memiliki sensor fisik.
pub fn has_smgr_sensors() -> bool {
    #[cfg(target_os = "linux")]
    {
        linux::has_smgr_sensors()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

/// Baca satu snapshot sensor dari `SNS_SMGR` dengan timeout singkat (fallback aman).
pub fn read_qrtr_snapshot() -> Option<SensorSnapshot> {
    #[cfg(target_os = "linux")]
    {
        linux::read_qrtr_snapshot()
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

/// Streaming persisten `ACCEL` + `GYRO` pada satu socket `AF_QIPCRTR` (20 Hz tanpa churn ADD/DELETE).
/// Callback dipanggil setiap kali indikasi `0x0022` tiba; kembalikan `false` untuk berhenti rapi.
pub fn stream_accel_gyro(
    rate_hz: u32,
    on_sample: impl FnMut(Option<Vec3>, Option<Vec3>) -> bool,
) -> bool {
    #[cfg(target_os = "linux")]
    {
        linux::stream_accel_gyro(rate_hz, on_sample)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (rate_hz, on_sample);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encode_and_parse_qmi_header() {
        let pkt = encode_qmi_req(7, MSG_ALL_SENSOR_INFO, &[]);
        assert_eq!(pkt, vec![0x00, 0x07, 0x00, 0x05, 0x00, 0x00, 0x00]);
        let (hdr, rest) = parse_qmi_header(&pkt).unwrap();
        assert_eq!(hdr.cntl_flag, QMI_CNTL_REQ);
        assert_eq!(hdr.txn_id, 7);
        assert_eq!(hdr.msg_id, MSG_ALL_SENSOR_INFO);
        assert_eq!(hdr.msg_len, 0);
        assert!(rest.is_empty());
    }

    #[test]
    fn test_parse_all_sensor_info_land_layout() {
        let mut payload = Vec::new();
        push_tlv(&mut payload, 0x02, &[0x00, 0x00]);
        let mut list = vec![4u8];
        for (id, name) in [(0u8, "ACCEL"), (10, "GYRO"), (20, "MAG"), (40, "PROX_LIGHT")] {
            list.push(id);
            list.push(name.len() as u8);
            list.extend_from_slice(name.as_bytes());
        }
        push_tlv(&mut payload, 0x03, &list);

        let mut resp = vec![QMI_CNTL_RESP, 1, 0, 0x05, 0x00];
        resp.extend_from_slice(&(payload.len() as u16).to_le_bytes());
        resp.extend_from_slice(&payload);

        let parsed = parse_all_sensor_info(&resp).unwrap();
        assert_eq!(parsed.len(), 4);
        assert_eq!(parsed[0].sensor_id, 0);
        assert_eq!(parsed[0].short_name, "ACCEL");
        assert_eq!(parsed[1].sensor_id, 10);
        assert_eq!(parsed[1].short_name, "GYRO");
        assert_eq!(parsed[2].sensor_id, 20);
        assert_eq!(parsed[2].short_name, "MAG");
        assert_eq!(parsed[3].sensor_id, 40);
        assert_eq!(parsed[3].short_name, "PROX_LIGHT");
    }

    #[test]
    fn test_parse_single_sensor_info() {
        let mut payload = Vec::new();
        push_tlv(&mut payload, 0x02, &[0x00, 0x00]);
        let name = b"BMI160 Accelerometer";
        let vendor = b"BOSCH";
        let mut entry = vec![1u8, 0, 0, name.len() as u8];
        entry.extend_from_slice(name);
        entry.push(vendor.len() as u8);
        entry.extend_from_slice(vendor);
        entry.extend_from_slice(&2062200u32.to_le_bytes());
        entry.extend_from_slice(&200u16.to_le_bytes());
        entry.extend_from_slice(&[0u8; 15]);
        push_tlv(&mut payload, 0x03, &entry);

        let mut resp = vec![QMI_CNTL_RESP, 2, 0, 0x06, 0x00];
        resp.extend_from_slice(&(payload.len() as u16).to_le_bytes());
        resp.extend_from_slice(&payload);

        let details = parse_single_sensor_info(&resp).unwrap();
        assert_eq!(details.len(), 1);
        assert_eq!(details[0].name, "BMI160 Accelerometer");
        assert_eq!(details[0].vendor, "BOSCH");
        assert_eq!(details[0].version, 2062200);
        assert_eq!(details[0].max_sample_rate_hz, 200);
    }

    #[test]
    fn test_encode_report_req_and_parse_ind() {
        let req = encode_report_req(1, 3, true, 10, &[(SENSOR_ID_ACCEL, 0), (SENSOR_ID_GYRO, 0)]);
        let (hdr, payload) = parse_qmi_header(&req).unwrap();
        assert_eq!(hdr.msg_id, MSG_REPORT_REQ);
        let tlvs = parse_tlvs(payload);
        assert_eq!(tlvs[0], (0x01, &[3u8][..]));
        assert_eq!(tlvs[1], (0x02, &[1u8][..]));
        assert_eq!(tlvs[2].0, 0x03);
        assert_eq!(tlvs[3].0, 0x04);
        assert_eq!(tlvs[3].1.len(), 1 + 2 * 8);
        assert_eq!(tlvs[3].1[0], 2);

        // Paket asli 51-byte dari Redmi 3S BMI160 Accel (0.4238, -0.7123, -9.9048) m/s²
        let accel_ind: [u8; 51] = [
            0x04, 0x01, 0x00, 0x22, 0x00, 0x2c, 0x00,
            0x01, 0x01, 0x00, 0x01,
            0x02, 0x0d, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0xde, 0x1b, 0xb8, 0x04, 0x00, 0x00, 0x01, 0x00,
            0x03, 0x11, 0x00, 0x01, 0x7c, 0x6c, 0x00, 0x00, 0xa8, 0x49, 0xff, 0xff, 0x5e, 0x18, 0xf6, 0xff, 0x00, 0x00, 0x00, 0x00,
            0x10, 0x01, 0x00, 0x00,
        ];
        let (rid, status, rep_items) = parse_report_ind(&accel_ind).unwrap();
        assert_eq!(rid, 1);
        assert_eq!(status, 0);
        assert_eq!(rep_items.len(), 1);
        let mut snap = SensorSnapshot::default();
        apply_report_items(&mut snap, &rep_items);
        let accel = snap.accel.unwrap();
        assert!((accel.x - 0.4238).abs() < 0.001);
        assert!((accel.y - (-0.7123)).abs() < 0.001);
        assert!((accel.z - (-9.9048)).abs() < 0.001);

        // Paket asli 51-byte dari Redmi 3S LTR55X Light (15.0 lux)
        let light_ind: [u8; 51] = [
            0x04, 0x01, 0x00, 0x22, 0x00, 0x2c, 0x00,
            0x01, 0x01, 0x00, 0x05,
            0x02, 0x0d, 0x00, 0x01, 0x28, 0x01, 0x00, 0x01, 0x9a, 0x0f, 0xba, 0x04, 0x00, 0x00, 0x01, 0x00,
            0x03, 0x11, 0x00, 0x01, 0x00, 0x00, 0x0f, 0x00, 0x07, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x10, 0x01, 0x00, 0x00,
        ];
        let (rid, status, rep_items) = parse_report_ind(&light_ind).unwrap();
        assert_eq!(rid, 5);
        assert_eq!(status, 0);
        apply_report_items(&mut snap, &rep_items);
        assert!((snap.light_lux.unwrap() - 15.0).abs() < 0.001);
    }
}
