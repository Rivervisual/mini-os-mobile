//! Task View: tombol dan bilah RAM. Kartu, gesernya, dan gambar app di dalamnya ada di `mini/tasks.rs`.
use super::{Aksi, Jembatan};
use crate::apps::layar::{TaskviewAksi as A, TaskviewData, TaskviewKartu, TaskviewLabel, TaskviewRuas};
use crate::canvas::Backbuffer;
use crate::mini::state::MiniAction;
use crate::mini::MiniOs;
use mini_ui_kit::MiniIcon;

pub(super) struct L;

/// Satu app terbuka, seperti `RECENT` di mockup.
pub(in crate::mini) struct Kartu {
    pub nama: String,
    pub ikon: MiniIcon,
    /// Ikonnya gambar APK, digambar terpisah.
    pub apk: bool,
    pub android: bool,
    /// 0 = app bawaan, atau app Android yang belum terukur.
    pub mb: u64,
    pub semat: bool,
    /// Kotak kartu, px CSS.
    pub kotak: [f32; 4],
}

pub(in crate::mini) struct Ram {
    pub total: u64,
    pub bebas: u64,
    pub mini: u64,
}

const SELA: f32 = 3.0;

/// Ruas bilah RAM: (kunci app, x, lebar) dalam bagian lebar bilah; `None` = bukan app.
pub(in crate::mini) fn ruas(kartu: &[Kartu], r: &Ram, lebar: f32) -> Vec<(Option<usize>, u64, f32, f32)> {
    let app: u64 = kartu.iter().map(|k| k.mb).sum();
    let sistem = r.total.saturating_sub(r.bebas + r.mini + app);
    let mut isi = vec![(None, sistem), (None, r.mini)];
    isi.extend(kartu.iter().enumerate().filter(|k| k.1.mb > 0).map(|(i, k)| (Some(i), k.mb)));
    isi.push((None, r.bebas));
    let ruang = lebar - SELA * (isi.len() - 1) as f32;
    let bobot: Vec<f32> = isi.iter().map(|x| x.1 as f32).collect();
    let mut x = 0.0;
    isi.into_iter()
        .zip(crate::apps::kata::lebar(&bobot, ruang, 4.0))
        .map(|((i, mb), l)| {
            let ini = (i, mb, x / lebar, l / lebar);
            x += l + SELA;
            ini
        })
        .collect()
}

/// `kini` = kartu di tengah, `layar` = (lebar, tinggi) px CSS.
pub(in crate::mini) fn data(kartu: &[Kartu], r: &Ram, kini: usize, layar: (f32, f32)) -> TaskviewData {
    let (angka, satuan) = if r.bebas >= 1000 { (format!("{:.1}", r.bebas as f32 / 1024.0), "GB free") } else { (r.bebas.to_string(), "MB free") };
    let mut pita = ruas(kartu, r, layar.0 - 24.0);
    let bebas = pita.pop().expect("ruas kosong");
    let bawaan = kartu.get(kini).is_some_and(|k| !k.android);
    TaskviewData {
        ram_angka: angka,
        ram_satuan: satuan.into(),
        kosong: kartu.is_empty(),
        ada: !kartu.is_empty(),
        label: kartu
            .iter()
            .enumerate()
            .map(|(i, k)| TaskviewLabel {
                x: (k.kotak[0] + 2.0) / layar.0,
                y: (k.kotak[1] - 28.0) / layar.1,
                w: k.kotak[2] / layar.0,
                a: if i == kini { 1.0 } else { 0.5 },
                ada_ikon: !k.apk,
                apk: k.apk,
                ikon: k.ikon,
                nama: k.nama.clone(),
                semat: k.semat,
                mb: match (k.android, k.mb) {
                    (false, _) => "Built in".into(),
                    (true, 0) => String::new(),
                    (true, mb) => format!("{mb} MB"),
                },
            })
            .collect(),
        kartu: kartu
            .iter()
            .enumerate()
            .map(|(i, k)| TaskviewKartu { x: k.kotak[0] / layar.0, y: k.kotak[1] / layar.1, w: k.kotak[2] / layar.0, h: k.kotak[3], i: i as f32 })
            .collect(),
        ruas: pita
            .into_iter()
            .enumerate()
            .map(|(n, (i, mb, x, w))| {
                let warna = match (n, i) {
                    (0, _) => 14.0,
                    // app bawaan menumpang di Mini OS
                    (1, _) => if bawaan { 100.0 } else { 34.0 },
                    (_, i) => if i == Some(kini) { 100.0 } else { 34.0 },
                };
                TaskviewRuas {
                    x, w, warna,
                    pekat: warna > 70.0,
                    lebar: mb > 240,
                    nama: i.map_or(if n == 0 { "System".into() } else { String::new() }, |i| kartu[i].nama.clone()),
                }
            })
            .collect(),
        bebas_x: bebas.2,
        bebas_w: bebas.3,
        bebas_lebar: bebas.1 > 240,
        semat: kartu.get(kini).is_some_and(|k| k.semat),
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.tasks_open && !os.locked
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        os.render_task_view(bb);
    }
    fn bergerak(&self, os: &MiniOs) -> bool {
        os.kartu_terbang()
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Taskview(A::Kembali) => os.dispatch(MiniAction::GoHome),
            Aksi::Taskview(A::Tutup) => os.dispatch(MiniAction::TaskCloseAll),
            Aksi::Taskview(A::Semat) => os.semat_task(),
            Aksi::Taskview(A::Buka(i)) => os.dispatch(MiniAction::TaskOpen(i as usize)),
            _ => {}
        }
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        use crate::mini::state::MiniAppId as M;
        os.locked = false;
        os.active_app = None;
        os.task_list.clear();
        if keadaan != "kosong" {
            for app in [M::Files, M::Clock, M::Android, M::Weather, M::Android] {
                let pkg = (app == M::Android).then(|| if os.task_list.len() > 3 { ("com.brave.browser", "Brave") } else { ("com.aurora.store", "Aurora Store") });
                os.contoh_task(app, pkg);
            }
        }
        os.tasks_open = true;
        os.task_scroll.set_immediate(0.0);
        os.stats.mem_total_mb = 2048;
        os.stats.mem_used_mb = if keadaan == "kosong" { 594 } else { 594 + 618 + 214 };
        os.stats.ui_rss_kb = 34 * 1024;
        os.stats.app = [("com.brave.browser".to_string(), 618), ("com.aurora.store".to_string(), 214)].into();
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    #[test]
    fn bilah_ram_sebanding_dan_menandai_app_di_tengah() {
        let k = |nama: &str, mb| Kartu { nama: nama.into(), ikon: MiniIcon::Android, apk: false, android: mb > 0, mb, semat: false, kotak: [86.0, 146.0, 187.0, 333.0] };
        let semua = [k("Brave", 618), k("Weather", 0), k("Aurora Store", 214)];
        let r = Ram { total: 2048, bebas: 622, mini: 34 };
        let d = data(&semua, &r, 0, (360.0, 640.0));
        assert_eq!((d.ram_angka.as_str(), d.ram_satuan.as_str(), d.ruas.len()), ("622", "MB free", 4));
        assert!(d.ruas[2].pekat && !d.ruas[3].lebar && d.ruas[0].nama == "System");
        assert!((d.bebas_x + d.bebas_w - 1.0).abs() < 0.001, "bilahnya penuh");
        assert!(data(&semua, &r, 1, (360.0, 640.0)).ruas[1].pekat, "app bawaan menyalakan ruas Mini OS");
    }

    #[test]
    fn yang_disemat_tidak_ikut_ditutup() {
        let mut hp = Hp::baru("taskview");
        L.potret(&mut hp.os, "kosong");
        hp.diam();
        assert!(hp.os.debug_kadar(Aksi::Taskview(A::Kembali)).is_some() && hp.os.debug_kadar(Aksi::Taskview(A::Tutup)).is_none());
        L.potret(&mut hp.os, "-");
        hp.diam();
        assert_eq!(hp.os.task_list.len(), 5);
        // geser ke samping memindah satu kartu, lalu sematkan yang di tengah
        hp.geser((500, 600), (300, 600));
        let pin = hp.os.debug_kadar(Aksi::Taskview(A::Semat)).unwrap();
        hp.geser(pin, pin);
        hp.os.dispatch(MiniAction::TaskCloseAll);
        hp.diam();
        assert_eq!(hp.os.task_list.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(), ["Weather"]);
        hp.geser((360, 600), (360, 300));
        assert!(hp.os.task_list.is_empty(), "geser ke atas menutup");
        hp.ketuk(Aksi::Taskview(A::Kembali));
        assert!(!hp.os.tasks_open);
    }
}
