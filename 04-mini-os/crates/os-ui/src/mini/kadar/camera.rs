//! Camera: bidikan, pencahayaan yang ditarik, mode, dan zoom. Belum ada driver kamera, jadi tidak ada
//! gambar yang disimpan dan layarnya mengatakan itu.
use std::time::Instant;

use super::{Aksi, Jembatan};
use crate::apps::layar::{camera, CameraAksi as A, CameraData, CameraHist, CameraZum};
use crate::apps::photos::tutupi;
use crate::canvas::Backbuffer;
use crate::mini::anim::{blit_pixels, Rect};
use crate::mini::state::{MiniAction, MiniAppId, ScreenAct};
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

pub(super) struct L;

/// `MO.shutter` di mockup.
const KILAT: f32 = 0.26;

struct Kamera {
    /// Pencahayaan, -2..2, dan nilainya saat jari turun.
    ev: f32,
    awal: f32,
    zum: u32,
    video: bool,
    depan: bool,
    rekam: Option<Instant>,
    kilat: Option<Instant>,
}

impl Default for Kamera {
    fn default() -> Self {
        Kamera { ev: 0.0, awal: 0.0, zum: 1, video: false, depan: false, rekam: None, kilat: None }
    }
}

impl Kamera {
    /// Bagian 0..1 animasi kilat; `None` bila sudah selesai.
    fn maju_kilat(&self) -> Option<f32> {
        self.kilat.map(|t| t.elapsed().as_secs_f32() / KILAT).filter(|m| *m < 1.0)
    }

    fn data(&self, siap: bool) -> CameraData {
        let e = self.ev;
        let tanda = if e > 0.0 { "+" } else if e < 0.0 { "−" } else { "" };
        let lama = self.rekam.map_or(0, |t| t.elapsed().as_secs());
        let kilat = self.maju_kilat();
        let bukit = |i: f32, pusat: f32, lebar: f32| (-((i - pusat - e * 8.0) / lebar).powi(2)).exp();
        CameraData {
            minta: !siap,
            siap,
            judul: if self.depan { "No front camera yet" } else { "No camera yet" }.into(),
            sub: "No camera driver on this device yet".into(),
            lebih: e > 0.0,
            kurang: e < 0.0,
            pekat: e.abs() * 0.26,
            ev: format!("{tanda}{:.1}", e.abs()),
            hist: (0..45).map(|i| i as f32).map(|i| CameraHist { h: (bukit(i, 22.0, 9.0) * 0.8 + bukit(i, 34.0, 4.0) * 0.35) * 78.0 + 3.0 }).collect(),
            kilat: kilat.is_some(),
            kilat_isi: 1.0 - kilat.unwrap_or(1.0),
            foto: !self.video,
            video: self.video,
            merekam: self.rekam.is_some(),
            lama: format!("{:02}:{:02}", lama / 60, lama % 60),
            zum: [1, 2, 4].map(|n| CameraZum { n: n as f32, t: format!("{n}×"), pilih: n == self.zum }).into(),
            ikon: match (self.video, self.rekam.is_some()) {
                (false, _) => MiniIcon::Shutter,
                (true, false) => MiniIcon::Record,
                (true, true) => MiniIcon::Stop,
            },
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Camera)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let siap = os.prefs.camera == Some(true) || os.system.camera_once;
        let data = os.simpanan::<Kamera>().data(siap);
        os.pasang(bb, camera(&data), (0.0, 1.0), Aksi::Camera);
        // tombol kiri menampilkan foto terakhir
        let Some((x, y, w, h)) = os.kadar.as_ref().and_then(|s| s.daerah(Aksi::Camera(A::Galeri))) else { return };
        let g = super::photos::galeri(os);
        if let Some(foto) = g.terakhir().and_then(|p| g.gambar(&p)) {
            let c = tutupi(&foto, w, h);
            blit_pixels(bb, &c.px, c.w, c.h, Rect::new(x, y, w, h), (14.0 * SKALA) as i32, 255);
        }
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kadar_simpanan_baca::<Kamera>().is_some_and(|k| k.rekam.is_some() || k.maju_kilat().is_some())
    }
    fn turun(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32) {
        let k = os.simpanan::<Kamera>();
        k.awal = k.ev;
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        if aksi != Some(Aksi::Camera(A::Terang)) {
            return false;
        }
        let dy = dy as f32 * super::TINGGI_DESAIN / os.height as f32;
        let k = os.simpanan::<Kamera>();
        k.ev = ((k.awal - dy / 70.0) * 10.0).round().clamp(-20.0, 20.0) / 10.0;
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Camera(a) = aksi else { return };
        let k = os.simpanan::<Kamera>();
        match a {
            A::Izinkan => os.dispatch(MiniAction::Screen(ScreenAct::AskCamera)),
            A::Terang => {}
            A::Mode(i) => {
                k.video = i == 1;
                k.rekam = None;
            }
            A::Zum(n) => k.zum = n,
            A::Tukar => k.depan ^= true,
            A::Galeri => os.dispatch(MiniAction::OpenApp(MiniAppId::Photos)),
            A::Jepret if !k.video => {
                k.kilat = Some(Instant::now());
                os.show_toast("No camera driver yet, photo not saved");
            }
            A::Jepret => match k.rekam.take() {
                None => k.rekam = Some(Instant::now()),
                Some(_) => os.show_toast("No camera driver yet, video not saved"),
            },
        }
    }
    fn tutup(&self, os: &mut MiniOs) {
        if os.kadar_simpanan_baca::<Kamera>().is_some() {
            os.simpanan::<Kamera>().rekam = None;
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.locked = false;
        os.active_app = Some(MiniAppId::Camera);
        if keadaan == "izin" {
            return;
        }
        os.prefs.camera = Some(true);
        let k = os.simpanan::<Kamera>();
        if keadaan == "video" {
            k.video = true;
            k.rekam = Instant::now().checked_sub(std::time::Duration::from_secs(7));
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn minta_izin_dari_layar() {
        let mut hp = Hp::baru("camera");
        hp.os.prefs.camera = Some(false);
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Camera));
        hp.os.modal = None;
        hp.diam();
        let (x, y) = hp.os.debug_kadar(Aksi::Camera(A::Izinkan)).expect("tombol izin");
        hp.geser((x, y), (x, y));
        assert!(hp.os.modal.is_some(), "dialog izin terbuka");
        hp.os.prefs.camera = Some(true);
        hp.os.modal = None;
        hp.diam();
        assert!(hp.os.debug_kadar(Aksi::Camera(A::Izinkan)).is_none());
    }

    #[test]
    fn pencahayaan_mode_dan_zoom() {
        let mut hp = Hp::baru("camera-kendali");
        hp.os.prefs.camera = Some(true);
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Camera));
        hp.diam();
        hp.geser((360, 700), (360, 560));
        assert_eq!(hp.os.simpanan::<Kamera>().ev, 1.0);
        hp.geser((360, 500), (360, 1000));
        assert_eq!(hp.os.simpanan::<Kamera>().ev, -2.0);
        hp.ketuk(Aksi::Camera(A::Zum(4)));
        hp.ketuk(Aksi::Camera(A::Mode(1)));
        hp.ketuk(Aksi::Camera(A::Jepret));
        let k = hp.os.simpanan::<Kamera>();
        assert!(k.zum == 4 && k.rekam.is_some());
        hp.ketuk(Aksi::Camera(A::Jepret));
        assert!(hp.os.simpanan::<Kamera>().rekam.is_none() && hp.os.toast.is_some());
    }
}
