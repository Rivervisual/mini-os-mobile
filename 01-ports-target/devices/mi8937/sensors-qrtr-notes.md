# Mi8937 (`land`) Sensor Hub — Pure-Rust `AF_QIPCRTR` Protocol Notes

Verified live on **Xiaomi Redmi 3S (`land`, MSM8937, kernel 4.19.325)** in RAM-only bring-up (zero Android HAL required for direct QMI queries).

## 1. Architecture Overview

```mermaid
flowchart TD
    A["os-init (keeps /dev/subsys_adsp open)"] --> B["ADSP / SSC ONLINE (node=5)"]
    A --> C["mknod /dev/sensors (501:0), /dev/diag (237:0)"]
    A --> D["Writable /mnt/vendor/persist/sensors/ (sns.reg, sensors_settings=1)"]
    C --> E["qrtr-ns -f 1 + sensors.qti (in bionic env)"]
    D --> E
    E --> F["SNS_REG2 & APSS QRTR services (node=1)"]
    B --> G["AF_QIPCRTR (family=42, SOCK_DGRAM)"]
    G --> H["os-hal pure-Rust QMI client"]
    H --> I["SNS_SMGR (svc=0x0100, node=5, port=8)"]
    I --> J["BMI160 Accel/Gyro, YAS537 Mag, LTR55X ALS/Prox"]
```

> **Note:** `sensors.qti` + `qrtr-ns` should still be started so the ADSP Sensor Registry (`SNS_REG2`) and calibration file (`sns.reg`) are served properly. Once `qrtr-ns` and `sensors.qti` are up, `os-hal` can talk **directly** to `SNS_SMGR` over `AF_QIPCRTR` in pure Rust (no `libsensor1.so`, no `sensors.ssc.so`, no Android HIDL binder needed).

## 2. Verified Hardware Inventory (`land`)

Queried live from `SNS_SMGR` (`node=5, port=8`) via `0x0005` + `0x0006`:

| SensorID | Short Name | Full Name | Vendor | Version | Max Rate |
|---:|---|---|---|---|---:|
| `0` | `ACCEL` | `BMI160 Accelerometer` | `BOSCH` | `2062200` | `200 Hz` |
| `10` | `GYRO` | `BMI160 Gyroscope` | `BOSCH` | `2062200` | `250 Hz` |
| `20` | `MAG` | `YAS537 Magnetometer` | `Yamaha` | `35193090` | `100 Hz` |
| `40` | `PROX_LIGHT` | `LTR55X ALSPRX` | `Liteon` | `1` | `5 Hz` |

## 3. OS Bring-Up Requirements (since `# CONFIG_DEVTMPFS is not set`)

1. **Keep `/dev/subsys_adsp` open** (already handled in `04-mini-os/crates/os-init/src/sys.rs`) so `adsp` stays `ONLINE`.
2. **Create character device nodes** (read dynamic majors from `/sys/class/*/dev` at boot rather than hardcoding):
   - `/dev/sensors` — observed `501:0` (`/sys/class/ssc/sensors/dev`)
   - `/dev/diag` — observed `237:0` (`/sys/class/diag/diag/dev`)
   - `/dev/adsprpc-smd` — observed `496:0` (`/sys/class/fastrpc/adsprpc-smd/dev`)
   - `/dev/subsys_adsp` — observed `244:1` (`/sys/class/subsys/subsys_adsp/dev`)
3. **Writable `/mnt/vendor/persist/sensors/`**:
   - Host mounts `mmcblk0p26` (`/mnt/vendor/persist`) **read-only**.
   - `sensors.qti` opens `/mnt/vendor/persist/sensors/sns.reg` (25,468 B) read-write and reads `sensors_settings` (`1` = SSC enabled).
   - Provide a writable tmpfs copy (inside bionic root `/mnt/vendor/persist/sensors/`) before starting `sensors.qti`.
4. **Minimal bionic daemons** (from `qti-min`, 1.1 MB total):
   - `qrtr-ns -f 1`
   - `sensors.qti` (drops privileges to UID/GID `9999`, opens `/dev/diag`, `/dev/sensors`, `sns.reg`, and QRTR/QMI sockets; 8 healthy threads).
   - `LD_LIBRARY_PATH` must include `qti-min/lib64`, `/vendor/lib64`, `/system/lib64`, and `/apex/com.android.runtime/lib64/bionic`.

## 4. `AF_QIPCRTR` Socket & Control Protocol

### Constants

```rust
pub const AF_QIPCRTR: i32 = 42;
pub const SOCK_DGRAM: i32 = 2;
pub const SOL_SOCKET: i32 = 1;
pub const SO_RCVTIMEO: i32 = 20;

pub const QRTR_PORT_CTRL: u32 = 0xffff_fffe;

pub const QRTR_TYPE_NEW_SERVER: u32 = 4;
pub const QRTR_TYPE_DEL_SERVER: u32 = 5;
pub const QRTR_TYPE_NEW_LOOKUP: u32 = 10;

pub const SNS_SMGR_SVC_ID: u32 = 256; // 0x0100
```

### Struct Layouts (C ABI, little-endian)

```rust
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct SockAddrQrtr {
    pub sq_family: u16, // AF_QIPCRTR (42)
    pub sq_node: u32,   // e.g. 1 = APSS, 5 = ADSP, 7 = WCNSS
    pub sq_port: u32,   // e.g. 8 = SNS_SMGR on land
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct QrtrCtrlPkt {
    pub cmd: u32, // QRTR_TYPE_*
    pub a: u32,   // service (for NEW_SERVER / DEL_SERVER / NEW_LOOKUP)
    pub b: u32,   // instance (service_version | instance_id << 8)
    pub c: u32,   // node
    pub d: u32,   // port
}
```

### Dynamic Service Discovery Flow

Always look up `SNS_SMGR` dynamically rather than hardcoding `node=5, port=8`:

1. `socket(AF_QIPCRTR, SOCK_DGRAM, 0)`.
2. `getsockname()` → obtain local `sq_node` (observed `1` on `land`).
3. `sendto()` a `QrtrCtrlPkt { cmd: QRTR_TYPE_NEW_LOOKUP, a: 0, b: 0, c: 0, d: 0 }` (or `a: SNS_SMGR_SVC_ID` to filter) to `SockAddrQrtr { sq_family: 42, sq_node: local.sq_node, sq_port: QRTR_PORT_CTRL }`.
4. Loop `recvfrom()` until `cmd == QRTR_TYPE_NEW_SERVER` with all zero fields (`END_OF_LOOKUP`).
5. Pick the entry matching `service == 256 (0x0100)` on ADSP (observed live: `SVC 256 (0x0100) inst=12801 node=5 port=8 SNS_SMGR`).

> Live scan on `land` returned **57 active QRTR services**: 30 on `node=5` (ADSP: `SNS_SMGR`, `SNS_TIME`, `SNS_SAM_*`), 24 on `node=1` (APSS: `SNS_SAM_STEP_COUNT`, `SNS_SAM_QUAT`, `52`, `4097`×20), and 3 on `node=7` (WCNSS: `15`, `51`, `256`).

## 5. QMI Framing Over QRTR

Every QMI message sent/received on a QRTR `SOCK_DGRAM` socket uses the standard 7-byte header (little-endian), followed by packed TLVs:

```text
Offset  Size  Field
0       1     cntl_flag  (0x00 = REQ, 0x02 = RESP, 0x04 = IND)
1       2     txn_id     (u16 LE, incremented per request)
3       2     msg_id     (u16 LE)
5       2     msg_len    (u16 LE, length of TLV payload following byte 6)
7       N     TLVs       (repeated: [type: u8][len: u16 LE][value: len bytes])
```

## 6. `SNS_SMGR` Messages

### 6.1 `SNS_SMGR_ALL_SENSOR_INFO_REQ_V01` (`msg_id = 0x0005`) — **LIVE VERIFIED**

- **Request**: 7-byte header only (`cntl_flag=0x00`, `msg_id=0x0005`, `msg_len=0`).
- **Response (`cntl_flag=0x02`, `msg_id=0x0005`)**:
  - TLV `0x02`: result (`[0x00, 0x00]` = success on `land`).
  - TLV `0x03`: `count: u8`, followed by `count` entries of:
    - `sensor_id: u8`
    - `short_name_len: u8`
    - `short_name: [u8; short_name_len]` (ASCII, e.g. `ACCEL`, `GYRO`, `MAG`, `PROX_LIGHT`)

### 6.2 `SNS_SMGR_SINGLE_SENSOR_INFO_REQ_V01` (`msg_id = 0x0006`) — **LIVE VERIFIED**

- **Request** (`msg_len=4`):
  - TLV `0x01`: `[0x01, 0x01, 0x00, sensor_id]`
- **Response (`cntl_flag=0x02`, `msg_id=0x0006`)**:
  - TLV `0x02`: result.
  - TLV `0x03`: `entry_count: u8`, followed by entries containing:
    - `data_type: u8`
    - `sensor_id: u8`
    - `name_len: u8`, `name: [u8; name_len]` (e.g. `BMI160 Accelerometer`)
    - `vendor_len: u8`, `vendor: [u8; vendor_len]` (e.g. `BOSCH`)
    - `version: u32 LE`
    - `max_sample_rate_hz: u16 LE`
    - remaining sensor metadata bytes (idle/active power, min/max range, resolution, flags — 21 bytes observed after `vendor` including `ver`+`rate`).

### 6.3 Streaming Reports (`SNS_SMGR_REPORT_REQ/RESP/IND_V01`) — **LIVE VERIFIED ON `land`**

Verified live on **Xiaomi Redmi 3S (`land`, MSM8937)** with all 5 physical sensors:

| Sensor | `SensorId:DataType` | Sample Live Reading |
|---|---|---|
| BMI160 Accel | `0:0` | `(0.4238, -0.7123, -9.9048)` m/s² |
| BMI160 Gyro | `10:0` | `(-0.0021, -0.0075, -0.0011)` rad/s |
| YAS537 Mag | `20:0` | `(0.5237, -1.1555, 0.0990)` |
| LTR55X Prox | `40:0` | `x = 0.0`, `y = 92.0` |
| LTR55X Light | `40:1` | `15.0` lux |

Exact wire format observed:

- **`SNS_SMGR_BUFFERING_REQ_V01` (`msg_id = 0x0021`)** — **VERIFIED 19.7 ms / 50.7 Hz zero-batching!**
  - TLV `0x01` (`ReportId`, 1 B): caller-chosen `u8` (e.g. `1..=5`, one per sensor on `land`).
  - TLV `0x02` (`Action`, 1 B): `1` = `ADD`, `2` = `DELETE`.
  - TLV `0x03` (`ReportRate`, 4 B LE): **Q16.16 Hz** (`rate_hz << 16`, e.g. `50 << 16` = flush every `19.7 ms`!).
  - TLV `0x04` (`Item`, variable — **no `BufferFactor` TLV**): `count: u8`, followed by **8-byte** items:
    - `SensorId: u8`, `DataType: u8`, `Decimation: u8` (`0`), `Calibration: u8` (`1`), `SampleRate: u16 LE` (**Hz — e.g. `50` = verified `19.7 ms` / `50.7 Hz`!**), `SampleQuality: u16 LE` (`0`).
- **`SNS_SMGR_REPORT_RESP_V01` (`msg_id = 0x0021`, `cntl_flag=0x02`, 20 B)**:
  - TLV `0x02` (2 B): `[0x00, 0x00]` = `SUCCESS`.
  - TLV `0x10` (1 B): echoed `ReportId`.
  - TLV `0x11` (1 B): `AckNak` (`1` = ACK).
- **`SNS_SMGR_REPORT_IND_V01` (`msg_id = 0x0022`, `cntl_flag=0x04`, 51 B)**:
  - TLV `0x01` (1 B): `ReportId`.
  - TLV `0x02` (`1 + 12*N` B): `count: u8`, 12-byte headers `[SensorId, DataType, Quality, Flags, TimeStamp: u32 LE, ...]`.
  - TLV `0x03` (`1 + 16*N` B): `count: u8`, 16-byte samples `[x: i32 LE, y: i32 LE, z: i32 LE, pad: 4 B]` (Q16.16 fixed-point, divide by `65536.0`).
  - TLV `0x10` (1 B): `status` (`0x00` = OK).

## 7. Notes on Cleanup & Verification Tools

- Live bring-up verified with two standalone zero-dep `aarch64-unknown-linux-musl` Rust binaries: `qrtr_lookup` (57 services) and `sns_query` (4 sensors above).
- Reference init files in `vendor.img`: `/etc/sensors/hals.conf` (`sensors.ssc.so`), `/bin/init.qcom.sensors.sh` (`chown system.system /persist/sensors`, `start vendor.sensors.qti`).
