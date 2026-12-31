//! App Android di antara dua pita OS: 24 px CSS di atas, area gesture di bawah. Digambar `render_android_surface`.
use super::Jembatan;
use crate::canvas::Backbuffer;
use crate::mini::MiniOs;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, _os: &mut MiniOs, _bb: &mut Backbuffer) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.locked = false;
        os.active_app = Some(crate::mini::state::MiniAppId::Android);
        os.android.active_pkg = Some("com.brave.browser".into());
        os.android.launching_name = None;
        os.android_fb.pixels.fill(0xF4F4F6);
        os.android_fb_valid = true;
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::{NAV_H, STATUS_H};

    #[test]
    fn pita_menutup_atas_dan_bawah_app() {
        let mut hp = Hp::baru("droid");
        L.potret(&mut hp.os, "-");
        hp.diam();
        let dasar = hp.os.tokens().base_bg;
        let titik = |y: i32| hp.bb.pixels[(y * hp.bb.width + 200) as usize] & 0xFF_FFFF;
        assert_eq!((titik(2), titik(hp.os.height - NAV_H + 4)), (dasar, dasar));
        assert_eq!((titik(STATUS_H), titik(hp.os.height - NAV_H - 1)), (0xF4F4F6, 0xF4F4F6));
    }
}
