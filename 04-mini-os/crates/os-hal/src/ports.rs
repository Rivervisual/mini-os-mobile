//! Kontrak rinci 3 pintu vital (`WifiPort`, `ModemPort`, `CameraPort`).
//! Memastikan UI (`os-ui`) dan portinger HP fisik memakai 1 kontrak seragam.
//! Backend vendor nyata (QMI/QRTR, CCCI/AT, MBIM, ISP/HAL3) tinggal mengimplementasikan
//! trait di sini tanpa mengubah kode UI atau `os-init`.

use crate::camera;
use crate::device::Device;
use crate::radio::{self, WifiNetwork};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PortError {
    /// Chip tidak hadir di HP ini atau dimatikan di `device.toml`.
    Absent,
    /// Fitur belum didukung oleh backend aktif di perangkat ini.
    Unsupported(&'static str),
    /// Kesalahan I/O atau perintah sistem saat mengakses hardware.
    Io(String),
}

// =========================================================================
// #25 Wi-Fi
// =========================================================================

pub trait WifiPort: Send + Sync {
    fn init_driver(&self) -> Result<(), PortError>;
    fn scan(&self) -> Result<Vec<WifiNetwork>, PortError>;
    fn connect(&self, ssid: &str, password: &str) -> Result<String, PortError>;
    fn disconnect(&self) -> Result<(), PortError>;
    fn set_hotspot(&self, enabled: bool, ssid: &str, password: &str) -> Result<(), PortError> {
        #[cfg(unix)]
        {
            use std::process::Command;
            if !enabled {
                let _ = Command::new("killall").arg("hostapd").status();
                let _ = Command::new("ip").args(["link", "set", "wlan1", "down"]).status();
                return Ok(());
            }
            if password.len() < 8 {
                return Err(PortError::Io("Hotspot password min 8 chars".into()));
            }
            let hostapd_vendor = "/gpuroot-real/vendor/bin/hw/hostapd";
            if !std::path::Path::new(hostapd_vendor).exists() {
                return Err(PortError::Unsupported("hostapd_not_found"));
            }
            let conf = format!(
                "interface=wlan1\ndriver=nl80211\nssid={ssid}\nhw_mode=g\nchannel=6\nwpa=2\nwpa_passphrase={password}\nwpa_key_mgmt=WPA-PSK\nrsn_pairwise=CCMP\n"
            );
            std::fs::write("/gpuroot-real/mnt/hostapd.conf", conf)
                .map_err(|e| PortError::Io(format!("write hostapd.conf: {e}")))?;
            let _ = Command::new("ip").args(["link", "set", "wlan1", "up"]).status();
            let _ = Command::new("ip").args(["addr", "replace", "192.168.43.1/24", "dev", "wlan1"]).status();
            let status = Command::new("chroot")
                .env(
                    "LD_LIBRARY_PATH",
                    "/vendor/lib64:/system/lib64:/apex/com.android.runtime/lib64/bionic:/apex/com.android.vndk.current/lib64",
                )
                .args(["/gpuroot-real", "/vendor/bin/hw/hostapd", "-B", "/mnt/hostapd.conf"])
                .status()
                .map_err(|e| PortError::Io(format!("spawn hostapd: {e}")))?;
            if !status.success() {
                return Err(PortError::Io(format!("hostapd exit {status}")));
            }
            if std::path::Path::new("/mnt/cache/minios/dhcpd_mini").exists() {
                let _ = Command::new("/mnt/cache/minios/dhcpd_mini").arg("wlan1").spawn();
            }
            Ok(())
        }
        #[cfg(not(unix))]
        {
            let _ = (enabled, ssid, password);
            Err(PortError::Unsupported("hotspot"))
        }
    }
}

/// Implementasi `WifiPort` standar Linux (`wpa_supplicant` + dispatcher `device.wifi_driver`).
pub struct LinuxWifiPort {
    pub iface: String,
}

impl Default for LinuxWifiPort {
    fn default() -> Self {
        Self {
            iface: "wlan0".into(),
        }
    }
}

impl WifiPort for LinuxWifiPort {
    fn init_driver(&self) -> Result<(), PortError> {
        let dev = Device::get();
        if !dev.has_feature("wifi") || dev.wifi_driver == "none" {
            return Err(PortError::Absent);
        }
        radio::start_wifi_driver(dev);
        Ok(())
    }

    fn scan(&self) -> Result<Vec<WifiNetwork>, PortError> {
        radio::scan_wifi_networks(&self.iface).map_err(PortError::Io)
    }

    fn connect(&self, ssid: &str, password: &str) -> Result<String, PortError> {
        radio::connect_wifi(&self.iface, ssid, password).map_err(PortError::Io)
    }

    fn disconnect(&self) -> Result<(), PortError> {
        radio::disconnect_wifi(&self.iface);
        Ok(())
    }
}

// =========================================================================
// #27 Modem Seluler (GSM / 2G / 3G / 4G LTE / 5G NR)
// =========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatType {
    None,
    Gsm2G,
    Umts3G,
    Lte4G,
    Nr5G,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SimState {
    Absent,
    LockedPin,
    Ready,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModemSnapshot {
    /// Indeks slot SIM (`0` = SIM1, `1` = SIM2 / eSIM).
    pub slot: u8,
    pub sim_state: SimState,
    pub rat: RatType,
    pub signal_dbm: Option<i32>,
    /// Kekuatan sinyal `0..=4` bar.
    pub signal_bars: u8,
    pub operator: Option<String>,
    pub data_connected: bool,
    pub volte_ready: bool,
}

pub trait ModemPort: Send + Sync {
    fn snapshot(&self, slot: u8) -> Result<ModemSnapshot, PortError>;
    fn set_mobile_data(&self, slot: u8, enabled: bool) -> Result<(), PortError> {
        let _ = (slot, enabled);
        Err(PortError::Unsupported("mobile_data"))
    }
    fn send_sms(&self, slot: u8, to: &str, body: &str) -> Result<(), PortError> {
        let _ = (slot, to, body);
        Err(PortError::Unsupported("sms"))
    }
    fn dial(&self, slot: u8, number: &str) -> Result<(), PortError> {
        let _ = (slot, number);
        Err(PortError::Unsupported("voice_call"))
    }
    fn hangup(&self) -> Result<(), PortError> {
        Err(PortError::Unsupported("voice_call"))
    }
}

/// Implementasi probe awal modem (sampai backend protokol QMI/QRTR/CCCI/MBIM dipasang per SoC).
pub struct ProbeModemPort;

impl ModemPort for ProbeModemPort {
    fn snapshot(&self, _slot: u8) -> Result<ModemSnapshot, PortError> {
        let r = radio::probe_radio();
        if !r.has_modem() {
            return Err(PortError::Absent);
        }
        Err(PortError::Unsupported("modem_protocol_backend"))
    }
}

// =========================================================================
// #33 Camera
// =========================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraFacing {
    Back,
    Front,
    External,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CameraDescriptor {
    pub id: u32,
    pub path: String,
    pub name: String,
    pub facing: CameraFacing,
    pub max_resolution: Option<(u32, u32)>,
}

pub trait CameraPort: Send + Sync {
    fn list(&self) -> Vec<CameraDescriptor>;
    fn start_preview(&self, id: u32, width: u32, height: u32) -> Result<(), PortError> {
        let _ = (id, width, height);
        Err(PortError::Unsupported("camera_preview"))
    }
    fn stop_preview(&self) -> Result<(), PortError> {
        Err(PortError::Unsupported("camera_preview"))
    }
    fn capture_photo(&self, id: u32, out_path: &str) -> Result<(), PortError> {
        let _ = (id, out_path);
        Err(PortError::Unsupported("camera_capture"))
    }
    fn set_recording(&self, id: u32, enabled: bool, out_path: &str) -> Result<(), PortError> {
        let _ = (id, enabled, out_path);
        Err(PortError::Unsupported("camera_video"))
    }
    fn set_autofocus(&self, enabled: bool) -> Result<(), PortError> {
        let _ = enabled;
        Err(PortError::Unsupported("camera_af"))
    }
    fn set_flash_sync(&self, enabled: bool) -> Result<(), PortError> {
        let _ = enabled;
        Err(PortError::Unsupported("camera_flash_sync"))
    }
}

/// Implementasi `CameraPort` berbasis enumerasi V4L2 (`/sys/class/video4linux`).
/// Backend stream/capture nyata (Media Controller / ISP / HAL3) dipasang per chipset.
pub struct V4l2CameraPort;

impl CameraPort for V4l2CameraPort {
    fn list(&self) -> Vec<CameraDescriptor> {
        camera::list_cameras()
            .into_iter()
            .map(|c| CameraDescriptor {
                id: c.index,
                path: c.path,
                facing: infer_facing(&c.name),
                name: c.name,
                max_resolution: None,
            })
            .collect()
    }
}

/// Tebak posisi lensa dari nama perangkat V4L2 bila dilaporkan driver.
pub fn infer_facing(name: &str) -> CameraFacing {
    let n = name.to_ascii_lowercase();
    if n.contains("front") || n.contains("selfie") {
        CameraFacing::Front
    } else if n.contains("rear") || n.contains("back") || n.contains("main") {
        CameraFacing::Back
    } else if n.contains("usb") || n.contains("uvc") || n.contains("ext") {
        CameraFacing::External
    } else {
        CameraFacing::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_port_methods_return_unsupported_without_panic() {
        let wifi = LinuxWifiPort::default();
        assert_eq!(wifi.set_hotspot(true, "ap", "12345678"), Err(PortError::Unsupported("hotspot")));

        let modem = ProbeModemPort;
        assert_eq!(modem.set_mobile_data(0, true), Err(PortError::Unsupported("mobile_data")));
        assert_eq!(modem.send_sms(0, "123", "hi"), Err(PortError::Unsupported("sms")));
        assert_eq!(modem.dial(0, "123"), Err(PortError::Unsupported("voice_call")));
        assert_eq!(modem.hangup(), Err(PortError::Unsupported("voice_call")));

        let cam = V4l2CameraPort;
        assert_eq!(cam.start_preview(0, 1280, 720), Err(PortError::Unsupported("camera_preview")));
        assert_eq!(cam.capture_photo(0, "/tmp/a.jpg"), Err(PortError::Unsupported("camera_capture")));
        assert_eq!(cam.set_recording(0, true, "/tmp/a.mp4"), Err(PortError::Unsupported("camera_video")));
        assert_eq!(cam.set_autofocus(true), Err(PortError::Unsupported("camera_af")));
        assert_eq!(cam.set_flash_sync(true), Err(PortError::Unsupported("camera_flash_sync")));
    }

    #[test]
    fn infers_camera_facing_labels() {
        assert_eq!(infer_facing("imx258 rear main"), CameraFacing::Back);
        assert_eq!(infer_facing("ov5670 front selfie"), CameraFacing::Front);
        assert_eq!(infer_facing("USB UVC webcam"), CameraFacing::External);
        assert_eq!(infer_facing("video0"), CameraFacing::Unknown);
    }
}
