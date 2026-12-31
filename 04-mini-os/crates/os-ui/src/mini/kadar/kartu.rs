//! Kartu melayang: notifikasi yang baru datang. Isinya surut lima detik; ketuk membuka, geser naik menutup.
use super::{Aksi, Jembatan};
use crate::apps::layar::{kartu, KartuAksi as A, KartuData};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;

pub(super) struct L;

/// `MO.banIn`, `MO.banShow`, `MO.banOut` di mockup.
const MASUK: f32 = 0.32;
const TAMPIL: f32 = 5.0;
const KELUAR: f32 = 0.2;
/// Umur seluruhnya.
pub(in crate::mini) const UMUR: f32 = MASUK + TAMPIL + KELUAR;

impl Jembatan for L {
    /// Melayang: kotak sentuhnya `notes.rects`.
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let Some((id, mulai)) = os.notes.heads_up else { return };
        let Some(n) = os.notes.list.iter().find(|n| n.id == id) else { return };
        let t = mulai.elapsed().as_secs_f32();
        let naik = os.notes.drag.filter(|d| d.0 == id).map_or(0, |d| d.2.min(0)) as f32 / mini_view::SKALA;
        let pergi = ((t - MASUK - TAMPIL) / KELUAR).clamp(0.0, 1.0);
        let y = -110.0 * (1.0 - mini_view::kurva((t / MASUK).min(1.0))) - 110.0 * pergi * pergi + naik;
        let data = KartuData { ikon: n.icon, judul: n.title.clone(), isi: n.body.clone(), sisa: 1.0 - ((t - MASUK) / TAMPIL).clamp(0.0, 1.0) };
        if let Some(k) = os.melayang(bb, kartu(&data), (y, 1.0), A::Ketuk, MiniAction::Diam) {
            os.atas.pop();
            os.notes.rects.push((id, k));
        }
    }
    fn ketuk(&self, _os: &mut MiniOs, _aksi: Aksi) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(crate::mini::state::MiniAppId::Calendar));
        os.notify(crate::mini::state::MiniAppId::Clock, "Dinner with Ibu", "In 30 minutes, at 19:00");
    }
}
