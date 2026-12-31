//! Menunggu app Android tampil: ikon, nama, dan petak yang berkedip.
use super::{Aksi, Jembatan};
use crate::apps::layar::{membuka, MembukaAksi as A, MembukaData, MembukaSel};
use crate::canvas::Backbuffer;
use crate::mini::anim::blit_icon;
use crate::mini::state::MiniAppId;
use crate::mini::MiniOs;

pub(super) struct L;

/// Persentase progres buka app Android (5–45% saat DockDroid boot, 45–96% menunggu frame pertama).
pub fn launch_pct(ready: bool, elapsed_s: f32) -> u8 {
    let t = elapsed_s.max(0.0);
    if !ready {
        (5.0 + 40.0 * (1.0 - (-t / 3.0).exp())).round().clamp(5.0, 45.0) as u8
    } else {
        (45.0 + 51.0 * (1.0 - (-t / 1.4).exp())).round().clamp(45.0, 96.0) as u8
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Android) && os.android.active_pkg.is_some() && os.android.launching_name.is_some()
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let gambar = os.android.active_pkg.as_deref().and_then(|p| os.android.apps.iter().find(|a| a.package == p)).and_then(|a| a.icon.clone());
        let pct = launch_pct(os.dockdroid_ready, os.android.launch_elapsed);
        let ket = if os.dockdroid_ready {
            format!("Opening · {pct}%")
        } else {
            format!("Starting Android · {pct}%")
        };
        let data = MembukaData {
            tanpa_gambar: gambar.is_none(),
            nama: os.android.launching_name.clone().unwrap_or_default(),
            sel: (0..15).map(|k| MembukaSel { d: (k % 5 + k / 5) as f32 * 0.09 }).collect(),
            ket,
        };
        os.pasang(bb, membuka(&data), (0.0, 1.0), Aksi::Membuka);
        let kotak = os.kadar.as_ref().and_then(|s| s.daerah(Aksi::Membuka(A::Ikon)));
        if let (Some(px), Some((x, y, w, _))) = (gambar, kotak) {
            blit_icon(bb, &px, x, y, w);
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.locked = false;
        os.active_app = Some(MiniAppId::Android);
        os.android.active_pkg = Some("com.brave.browser".into());
        os.android.launching_name = Some("Brave".into());
    }
}

#[cfg(test)]
mod tests {
    use super::launch_pct;

    #[test]
    fn launch_pct_monotonic_and_caps_below_100() {
        let a = launch_pct(false, 0.0);
        let b = launch_pct(false, 4.0);
        let c = launch_pct(true, 0.2);
        let d = launch_pct(true, 10.0);
        assert!(a >= 5 && b >= a && b <= 45);
        assert!(c >= 45 && d >= c && d <= 96);
    }
}
