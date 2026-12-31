use mini_view::SKALA;

use super::{Aksi, Jembatan};
use crate::apps::calendar::{jam_px, Draf};
use crate::apps::layar::{event, EventAksi as A};
use super::formulir::{Formulir, Jenis, Kolom};
use crate::apps::calendar::{pukul, Acara};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::MiniOs;

/// (keadaan saat jari turun, yang ditarik tepi bawah)
#[derive(Default)]
struct Tarik(Option<(Draf, bool)>);

pub(super) struct L;

/// Acara baru: judulnya ditanya sesudah jamnya dipilih.
fn tanya_judul(os: &mut MiniOs, draf: Draf) {
    let kolom = vec![Kolom { label: "Title", isi: String::new(), jenis: Jenis::Teks }];
    let simpan = |os: &mut MiniOs, f: Formulir| {
        let hari = super::calendar::terpilih(os);
        let draf = *os.simpanan::<Draf>();
        draf.simpan(&mut os.prefs.kv, hari, f.kolom[0].isi.trim());
        os.dispatch(MiniAction::SetPivot(0));
        os.show_toast(format!("Added at {}", pukul(draf.mulai)));
    };
    os.isi_formulir(Formulir {
        sub: Acara::baru(draf.mulai, draf.lama, "").rentang(),
        selesai: "Add",
        ..Formulir::baru("New event", kolom, simpan)
    });
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Calendar) && os.app_pivot == 1
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let hari = super::calendar::terpilih(os);
        let draf = *os.simpanan::<Draf>();
        let data = draf.data(&os.prefs.kv, hari, jam_px(os.height as f32 / SKALA));
        os.pasang(bb, event(&data), (0.0, 1.0), Aksi::Event);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let draf = *os.simpanan::<Draf>();
        os.simpanan::<Tarik>().0 = match aksi {
            Some(Aksi::Event(A::Blok)) => Some((draf, false)),
            Some(Aksi::Event(A::Gagang)) => Some((draf, true)),
            _ => None,
        };
    }
    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, _dx: i32, dy: i32) -> bool {
        let Some((awal, gagang)) = os.simpanan::<Tarik>().0 else { return false };
        let jam = jam_px(os.height as f32 / SKALA);
        os.simpanan::<Draf>().tarik(awal, gagang, dy as f32 / SKALA / jam);
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let hari = super::calendar::terpilih(os);
        let draf = *os.simpanan::<Draf>();
        match aksi {
            Aksi::Event(A::Simpan) if draf.indeks.is_none() => return tanya_judul(os, draf),
            Aksi::Event(A::Simpan) => {
                draf.simpan(&mut os.prefs.kv, hari, "");
                os.show_toast("Time changed");
            }
            Aksi::Event(A::Batal) => {}
            _ => return,
        }
        os.dispatch(MiniAction::SetPivot(0));
    }
    fn di_dalam(&self, _os: &MiniOs) -> bool {
        true
    }
    fn kembali(&self, os: &mut MiniOs) -> bool {
        os.dispatch(MiniAction::SetPivot(0));
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        super::calendar::siapkan_potret(os);
        *os.simpanan::<Draf>() = Draf::default();
        os.app_pivot = 1;
    }
}
