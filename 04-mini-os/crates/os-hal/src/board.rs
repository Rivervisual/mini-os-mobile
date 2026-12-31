//! 1 Pintu Hardware (`Board`) untuk Mini OS — tepat 34 pintu standar.
//! Setiap pintu melaporkan status nyata di HP fisik (`Ready`, `Absent`, atau `Degraded`).

use std::path::Path;
use std::sync::OnceLock;

use crate::audio;
use crate::camera;
use crate::device::Device;
use crate::doors;
use crate::led;
use crate::power;
use crate::radio;
use crate::sensor;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DoorStatus {
    /// Aktif dengan nama backend nyata (mis. `"linux-sysfs"`, `"qcom-wcnss"`, `"qcom-mdp5"`).
    Ready(&'static str),
    /// Chip tidak ada di HP ini atau dimatikan lewat `features` di `device.toml`.
    Absent,
    /// Node terdeteksi tetapi konfigurasi/driver belum lengkap.
    Degraded(String),
}

impl DoorStatus {
    pub fn is_ready(&self) -> bool {
        matches!(self, DoorStatus::Ready(_))
    }

    pub fn label(&self) -> String {
        match self {
            DoorStatus::Ready(b) => format!("Ready ({b})"),
            DoorStatus::Absent => "Absent".into(),
            DoorStatus::Degraded(msg) => format!("Degraded ({msg})"),
        }
    }
}

/// Pintu tunggal untuk mengakses profil perangkat & status 34 pintu hardware.
pub struct Board {
    pub device: &'static Device,
}

impl Board {
    /// Satu-satunya titik akses global profil & status hardware di seluruh OS.
    pub fn global() -> &'static Self {
        static BOARD: OnceLock<Board> = OnceLock::new();
        BOARD.get_or_init(|| Board {
            device: Device::get(),
        })
    }

    pub fn wifi_port(&self) -> crate::ports::LinuxWifiPort {
        crate::ports::LinuxWifiPort::default()
    }

    pub fn modem_port(&self) -> crate::ports::ProbeModemPort {
        crate::ports::ProbeModemPort
    }

    pub fn camera_port(&self) -> crate::ports::V4l2CameraPort {
        crate::ports::V4l2CameraPort
    }

    /// Ringkasan berurutan tepat 34 pintu hardware standar.
    pub fn summary(&self) -> Vec<(&'static str, DoorStatus)> {
        let d = self.device;
        let issues = d.validate();
        let dev_status = if issues.is_empty() {
            DoorStatus::Ready("device.toml")
        } else {
            DoorStatus::Degraded(format!("{} issue(s)", issues.len()))
        };

        let storage_status = if d.userdata.iter().any(|p| Path::new(p).exists())
            || !crate::storage::find_block_devs_by_partname("userdata").is_empty()
        {
            DoorStatus::Ready("linux-block")
        } else {
            DoorStatus::Absent
        };

        let memory_status = if Path::new("/sys/block/zram0").exists() {
            DoorStatus::Ready("zram+procfs")
        } else if Path::new("/proc/meminfo").exists() {
            DoorStatus::Ready("procfs")
        } else {
            DoorStatus::Absent
        };

        let fw_status = if !d.firmware.is_empty() {
            DoorStatus::Ready("device-firmware")
        } else if Path::new("/lib/firmware").is_dir() {
            DoorStatus::Ready("lib-firmware")
        } else {
            DoorStatus::Absent
        };

        let backlight_status = if power::detect_backlight().is_some() {
            DoorStatus::Ready("linux-backlight")
        } else {
            DoorStatus::Absent
        };

        let gpu_status = if !d.gpu_sysfs.is_empty() && Path::new(&d.gpu_sysfs).exists() {
            DoorStatus::Ready("vendor-gpu-sysfs")
        } else if Path::new("/dev/dri/renderD128").exists() {
            DoorStatus::Ready("drm-render")
        } else if Path::new("/dev/kgsl-3d0").exists() {
            DoorStatus::Ready("kgsl")
        } else if Path::new("/dev/mali0").exists() {
            DoorStatus::Ready("mali-kernel")
        } else {
            DoorStatus::Absent
        };

        let inp = doors::probe_input_slots();
        let touch_status = if d.has_feature("touch") && inp.has_touch {
            DoorStatus::Ready("evdev-touch")
        } else {
            DoorStatus::Absent
        };
        let keys_status = if inp.has_keys {
            DoorStatus::Ready("evdev-keys")
        } else {
            DoorStatus::Absent
        };
        let ptr_status = if inp.has_pointer_kbd {
            DoorStatus::Ready("evdev-hid")
        } else {
            DoorStatus::Absent
        };

        let torch_status = if led::detect_flashlight().is_some() {
            DoorStatus::Ready("leds-flash")
        } else {
            DoorStatus::Absent
        };
        let notify_led_status = if !led::detect_notify_leds().is_empty() {
            DoorStatus::Ready("leds-notify")
        } else {
            DoorStatus::Absent
        };

        let battery_status = if power::read_battery().is_some() {
            DoorStatus::Ready("power-supply")
        } else {
            DoorStatus::Absent
        };
        let charger_status = if Path::new("/sys/class/power_supply/usb").exists()
            || Path::new("/sys/class/power_supply/ac").exists()
        {
            DoorStatus::Ready("power-supply-usb")
        } else {
            DoorStatus::Absent
        };
        let cpufreq_status = if Path::new("/sys/devices/system/cpu/cpu0/cpufreq").exists() {
            DoorStatus::Ready("linux-cpufreq")
        } else {
            DoorStatus::Absent
        };

        let r = radio::probe_radio();
        let wifi_status = if !d.has_feature("wifi") || d.wifi_driver == "none" {
            DoorStatus::Absent
        } else if r.has_wifi() {
            if d.wifi_driver == "wcnss" {
                DoorStatus::Ready("qcom-wcnss")
            } else {
                DoorStatus::Ready("linux-wlan")
            }
        } else if d.wifi_driver == "wcnss" && Path::new("/sys/class/wcnss/wcnss_wlan/dev").exists() {
            DoorStatus::Degraded("wcnss belum aktif".into())
        } else {
            DoorStatus::Absent
        };
        let bt_status = if !d.has_feature("bluetooth") || d.bt_driver == "none" {
            DoorStatus::Absent
        } else if r.has_bluetooth() {
            match d.bt_driver.as_str() {
                "wcnss" => DoorStatus::Ready("bt-wcnss"),
                "hci-uart" => DoorStatus::Ready("bt-hci-uart"),
                _ => DoorStatus::Ready("linux-bt"),
            }
        } else if !d.bt_driver.is_empty() && d.bt_driver != "generic" {
            DoorStatus::Degraded(format!("{} belum aktif", d.bt_driver))
        } else {
            DoorStatus::Absent
        };
        let modem_status = if !d.has_feature("modem") || d.modem_driver == "none" {
            DoorStatus::Absent
        } else if r.has_modem() {
            match d.modem_driver.as_str() {
                "qcom-qmi" => DoorStatus::Ready("qcom-qmi"),
                "mtk-ccci" => DoorStatus::Ready("mtk-ccci"),
                "mbim" => DoorStatus::Ready("mbim"),
                _ => DoorStatus::Ready("modem-node"),
            }
        } else if !d.modem_driver.is_empty() {
            DoorStatus::Degraded(format!("{} belum aktif", d.modem_driver))
        } else {
            DoorStatus::Absent
        };

        let aud = audio::probe_audio();
        let audio_status = if !d.has_feature("audio") {
            DoorStatus::Absent
        } else if aud.has_speaker() || aud.has_mic() || !aud.cards.is_empty() {
            if !d.audio_hal.is_empty() && d.audio_hal != "default" {
                DoorStatus::Ready("alsa+vendor-hal")
            } else {
                DoorStatus::Ready("alsa-pcm")
            }
        } else if !d.audio_hal.is_empty() && d.audio_hal != "default" {
            DoorStatus::Degraded(format!("{} belum aktif", d.audio_hal))
        } else {
            DoorStatus::Absent
        };

        let cam_status = if !d.has_feature("camera") || d.camera_backend == "none" {
            DoorStatus::Absent
        } else if camera::has_camera() {
            match d.camera_backend.as_str() {
                "hal3" => DoorStatus::Ready("camera-hal3"),
                _ => DoorStatus::Ready("v4l2"),
            }
        } else if d.camera_backend == "hal3" {
            DoorStatus::Degraded("hal3 belum aktif".into())
        } else {
            DoorStatus::Absent
        };

        let sens = sensor::read_sensors();
        let sensor_status = if !d.has_feature("sensor") {
            DoorStatus::Absent
        } else if sens.accel.is_some()
            || sens.gyro.is_some()
            || sens.light_lux.is_some()
            || sens.proximity.is_some()
            || sens.mag.is_some()
            || sens.pressure_hpa.is_some()
        {
            if Path::new("/dev/m_gyro_misc").exists() || Path::new("/dev/m_acc_misc").exists() {
                DoorStatus::Ready("mtk-sensor")
            } else {
                DoorStatus::Ready("linux-iio")
            }
        } else {
            DoorStatus::Absent
        };

        vec![
            // Inti (8)
            ("device", dev_status),
            ("probe", DoorStatus::Ready("sysfs-probe")),
            ("storage", storage_status),
            ("memory", memory_status),
            ("sysctrl", DoorStatus::Ready("pid1-syscall")),
            ("firmware", fw_status),
            ("rtc", doors::probe_rtc()),
            ("watchdog", doors::probe_watchdog()),
            // Display & Grafis (5)
            ("display", doors::probe_display(d)),
            ("backlight", backlight_status),
            ("gpu", gpu_status),
            ("codec", doors::probe_codec()),
            ("ext_display", doors::probe_ext_display()),
            // Input & Feedback (6)
            ("touch", touch_status),
            ("keys", keys_status),
            ("pointer_kbd", ptr_status),
            ("haptics", doors::probe_haptics()),
            ("flashlight", torch_status),
            ("notify_led", notify_led_status),
            // Daya & Termal (5)
            ("battery", battery_status),
            ("charger", charger_status),
            ("suspend", doors::probe_suspend()),
            ("cpufreq", cpufreq_status),
            ("thermal", doors::probe_thermal()),
            // Radio & Konektivitas (7)
            ("wifi", wifi_status),
            ("bluetooth", bt_status),
            ("modem", modem_status),
            ("gnss", doors::probe_gnss()),
            ("nfc", doors::probe_nfc()),
            ("usb_gadget", doors::probe_usb_gadget()),
            ("ir_fm", doors::probe_ir_fm()),
            // Media & Sensor (3)
            ("audio", audio_status),
            ("camera", cam_status),
            ("sensor", sensor_status),
        ]
    }

    pub fn format_summary(&self) -> String {
        let mut out = format!("=== os-hal Board: {} (34 pintu) ===\n", self.device.name);
        for (i, (id, status)) in self.summary().into_iter().enumerate() {
            out.push_str(&format!("  {:>2}. {:<12} : {}\n", i + 1, id, status.label()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_exposes_exact_34_unique_doors() {
        let doors = Board::global().summary();
        assert_eq!(doors.len(), 34, "expected 34 doors, got {}", doors.len());
        let mut ids: Vec<&str> = doors.iter().map(|(id, _)| *id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 34, "door IDs must be unique");
    }
}
