//! Hardware Abstraction Layer (HAL) untuk memisahkan target VM Playground (QEMU)
//! dan HP fisik (profilnya di `device`).

pub mod audio;
pub mod board;
pub mod camera;
pub mod clock;
pub mod device;
pub mod doors;
pub mod led;
pub mod perf;
pub mod ports;
pub mod power;
pub mod probe;
pub mod radio;
pub mod sensor;
pub mod sensor_qrtr;
pub mod service;
pub mod storage;

/// Target eksekusi sistem operasi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuntimeTarget {
    /// Berjalan di QEMU ARM64 (`-M virt`) untuk pengujian cepat.
    QemuVirt,
    /// Berjalan di HP yang cocok dengan profil perangkat.
    Phone,
}
