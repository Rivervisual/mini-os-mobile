//! Satu layar, satu pasang berkas: `ui/<nama>.html` (tampilan) dan `apps/<nama>.rs` (logika).
pub mod alarm;
pub mod berkas;
pub mod calc;
pub mod calendar;
pub mod cuaca;
pub mod cari;
pub mod gerak;
pub mod irama;
pub mod kata;
pub mod kompas;
pub mod musik;
pub mod notes;
pub mod rekam;
pub mod riwayat;
pub mod pesan;
pub mod phone;
pub mod settings;
pub mod stopwatch;
pub mod tasks;
pub mod timer;
pub mod ubin;
pub mod water;

/// Kode hasil terjemahan semua `ui/*.html`.
pub mod layar {
    #![allow(clippy::all)]
    use mini_ui_kit::MiniIcon;
    use mini_view::taffy::prelude::*;
    use mini_view::taffy::Style;
    #[allow(unused_imports)]
    use mini_view::{gaya, sisi, Aktif, Animasi, Bayangan, FrameKunci, Kurva, Simpul, Warna};

    include!(concat!(env!("OUT_DIR"), "/layar.rs"));
}
pub mod photos;
