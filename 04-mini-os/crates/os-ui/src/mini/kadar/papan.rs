//! Riwayat salinan: isinya surut lalu hangus setelah satu jam, kecuali yang disematkan. Tidak ditulis ke berkas.
use std::time::{Duration, Instant};

use super::{Aksi, Jembatan};
use crate::apps::layar::{papan, PapanAksi as A, PapanData, PapanIsi};
use crate::canvas::Backbuffer;
use crate::mini::state::{MiniAction, MiniAppId, SettingsPage};
use crate::mini::MiniOs;

const UMUR: Duration = Duration::from_secs(3600);
const MAKS: usize = 6;

struct Salinan {
    teks: String,
    umur: Duration,
    semat: bool,
}

#[derive(Default)]
struct Papan {
    isi: Vec<Salinan>,
    /// Isi clipboard yang sudah tercatat.
    terakhir: String,
    /// Baris yang baru disalin ulang.
    baru: Option<usize>,
    dihitung: Option<Instant>,
}

impl MiniOs {
    /// Tiap detik: catat salinan baru, buang yang sudah satu jam.
    pub(in crate::mini) fn catat_salinan(&mut self) {
        let kini = self.clipboard.clone();
        let p = self.simpanan::<Papan>();
        let lewat = p.dihitung.replace(Instant::now()).map_or(Duration::ZERO, |t| t.elapsed());
        p.isi.iter_mut().for_each(|s| s.umur += lewat);
        p.isi.retain(|s| s.semat || s.umur < UMUR);
        if !kini.trim().is_empty() && kini != p.terakhir {
            p.isi.retain(|s| s.teks != kini);
            p.isi.insert(0, Salinan { teks: kini.clone(), umur: Duration::ZERO, semat: false });
            if p.isi.len() > MAKS {
                let buang = p.isi.iter().rposition(|s| !s.semat).unwrap_or(p.isi.len() - 1);
                p.isi.remove(buang);
            }
            p.terakhir = kini;
        }
    }
}

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Settings) && os.settings_page == SettingsPage::Clip
    }

    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let p = os.simpanan::<Papan>();
        let isi: Vec<PapanIsi> = p
            .isi
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let menit = 60 - (s.umur.as_secs() / 60).min(60);
                let baru = p.baru == Some(i);
                PapanIsi {
                    i: i as f32,
                    baru,
                    semat: s.semat,
                    sisa: if s.semat { 1.0 } else { menit as f32 / 60.0 },
                    teks: s.teks.lines().next().unwrap_or("").into(),
                    ket: if baru { "Copied again".into() } else if s.semat { "Pinned".into() } else { format!("{menit} min left") },
                }
            })
            .collect();
        os.pasang(bb, papan(&PapanData { kosong: isi.is_empty(), isi }), (0.0, 1.0), Aksi::Papan);
    }

    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Papan(a) = aksi else { return };
        let p = os.simpanan::<Papan>();
        p.baru = None;
        match a {
            A::Kembali => os.dispatch(MiniAction::NavBack),
            A::Bersih => p.isi.retain(|s| s.semat),
            A::Semat(i) => {
                if let Some(s) = p.isi.get_mut(i as usize) {
                    s.semat = !s.semat;
                }
            }
            A::Salin(i) => {
                if let Some(teks) = p.isi.get(i as usize).map(|s| s.teks.clone()) {
                    p.baru = Some(i as usize);
                    p.terakhir = teks.clone();
                    os.clipboard = teks;
                }
            }
        }
    }

    fn tutup(&self, os: &mut MiniOs) {
        os.simpanan::<Papan>().baru = None;
    }

    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.potret_halaman("clip");
        let contoh = [("ssh root@192.0.2.10", 3, false), ("Ferry leaves 08:00, book before Friday", 14, false), ("rivals.example/route/sabang", 31, false), ("555 0142", 47, false), ("Rice, eggs, chili, coffee", 52, true)];
        os.simpanan::<Papan>().isi = contoh.map(|(t, m, semat)| Salinan { teks: t.into(), umur: Duration::from_secs(m * 60), semat }).into();
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn salinan_dicatat_disematkan_dan_hangus() {
        let mut hp = Hp::baru("papan");
        for t in ["satu", "dua", "dua"] {
            hp.os.clipboard = t.into();
            hp.os.catat_salinan();
        }
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Settings));
        hp.diam();
        hp.os.dispatch(MiniAction::Settings(SettingsPage::Clip));
        hp.diam();
        // paling baru di atas; sematkan "satu", lalu bersihkan sisanya
        hp.ketuk(Aksi::Papan(A::Semat(1)));
        hp.ketuk(Aksi::Papan(A::Bersih));
        let isi: Vec<_> = hp.os.simpanan::<Papan>().isi.iter().map(|s| s.teks.clone()).collect();
        assert_eq!(isi, ["satu"]);
        hp.ketuk(Aksi::Papan(A::Salin(0)));
        assert_eq!(hp.os.clipboard, "satu");
        let p = hp.os.simpanan::<Papan>();
        p.isi[0].semat = false;
        p.isi[0].umur = UMUR;
        hp.os.catat_salinan();
        assert!(hp.os.simpanan::<Papan>().isi.is_empty(), "hangus setelah satu jam");
    }
}
