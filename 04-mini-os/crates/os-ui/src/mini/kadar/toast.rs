//! Pesan singkat di atas dek: isinya surut lima detik, tombolnya OK atau Undo.
use super::{Aksi, Jembatan};
use crate::apps::layar::{toast, ToastAksi as A, ToastData};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAction;
use crate::mini::{MiniOs, TOAST};

pub(super) struct L;

/// `MO.toastIn` di mockup.
const MASUK: f32 = 0.26;

impl Jembatan for L {
    /// Melayang: sentuhannya lewat `os.atas`, bukan lewat layar aktif.
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let (teks, label, habis, aksi) = match (&os.snack, &os.toast) {
            (Some(s), _) => (s.message.clone(), "Undo", s.until, MiniAction::Undo),
            (None, Some((teks, habis))) => (teks.clone(), "OK", *habis, MiniAction::HideToast),
            _ => return,
        };
        let sisa = habis.saturating_duration_since(std::time::Instant::now()).as_secs_f32() / TOAST.as_secs_f32();
        let p = mini_view::kurva(((1.0 - sisa) * TOAST.as_secs_f32() / MASUK).min(1.0));
        let data = ToastData { teks, label: label.into(), sisa };
        os.melayang(bb, toast(&data), (30.0 * (1.0 - p), p), A::Ketuk, aksi);
    }
    fn ketuk(&self, _os: &mut MiniOs, _aksi: Aksi) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::tasks::L.potret(os, "");
        let hapus = os.tasks.remove(0);
        os.snack = Some(crate::mini::modal::Snack::new("Task deleted".into(), crate::mini::modal::Undo::Task(0, hapus)));
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn toast_undo_mengembalikan_tugas() {
        let mut hp = Hp::baru("toast");
        L.potret(&mut hp.os, "");
        let awal = hp.os.tasks.len();
        hp.diam();
        assert!(hp.os.snack.is_some());
        hp.os.dispatch(MiniAction::Undo);
        assert_eq!(hp.os.tasks.len(), awal + 1);
        assert!(hp.os.snack.is_none());
    }
}
