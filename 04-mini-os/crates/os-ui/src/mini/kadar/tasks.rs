use mini_ui_kit::MiniIcon;
use mini_view::SKALA;

use super::formulir::{Formulir, Jenis, Kolom};
use super::{Aksi, Jembatan, BATAS_KETUK};
use crate::apps::layar::{tasks, TasksAksi as A};
use crate::apps::tasks as logika;
use crate::canvas::Backbuffer;
use crate::mini::modal::pilihan;
use crate::mini::state::{MiniAction, MiniAppId, TaskEntry};
use crate::mini::MiniOs;

/// Tugas yang sedang diganti namanya.
#[derive(Default)]
struct Ganti(usize);

#[derive(Default)]
struct Tarik {
    /// (indeks, persen saat jari turun, sudah digeser)
    baris: Option<(usize, u32, bool)>,
}

pub(super) struct L;

fn kolom(isi: String) -> Vec<Kolom> {
    vec![Kolom { label: "Task", isi, jenis: Jenis::Teks }]
}

fn lembar_tugas(os: &mut MiniOs, i: usize) {
    let Some(t) = os.tasks.get(i) else { return };
    let (nama, n) = (t.text.clone(), i as u32);
    let ganti = |os: &mut MiniOs, i: u32| {
        let i = i as usize;
        let Some(t) = os.tasks.get(i) else { return };
        let isi = kolom(t.text.clone());
        os.simpanan::<Ganti>().0 = i;
        os.isi_formulir(Formulir::baru("Rename task", isi, |os, f| {
            let i = os.simpanan::<Ganti>().0;
            if let Some(t) = os.tasks.get_mut(i) {
                logika::ganti(&mut os.prefs.kv, t, f.kolom[0].isi.trim().to_string());
            }
        }));
    };
    os.tanya(nama, "", vec![
        pilihan(MiniIcon::Edit, "Rename", MiniAction::Fungsi(ganti, n)),
        pilihan(MiniIcon::Trash, "Delete", MiniAction::Fungsi(|os, i| os.remove_task(i as usize), n)),
    ]);
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.active_app == Some(MiniAppId::Tasks)
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let data = logika::data(&os.prefs.kv, &os.tasks);
        os.pasang(bb, tasks(&data), (0.0, 1.0), Aksi::Tasks);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        let baris = match aksi {
            Some(Aksi::Tasks(A::Baris(i))) => os.tasks.get(i as usize).map(|t| (i as usize, logika::persen(&os.prefs.kv, t), false)),
            _ => None,
        };
        os.simpanan::<Tarik>().baris = baris;
    }
    fn geser(&self, os: &mut MiniOs, _aksi: Option<Aksi>, _x: i32, dx: i32, dy: i32) -> bool {
        let Some((i, awal, sudah)) = os.simpanan::<Tarik>().baris else { return false };
        let mendatar = sudah || (dx.abs() > BATAS_KETUK && dx.abs() > dy.abs());
        if !mendatar {
            // gerak tegak milik gulir; baris dilepas
            if dy.abs() > BATAS_KETUK {
                os.simpanan::<Tarik>().baris = None;
            }
            return false;
        }
        os.simpanan::<Tarik>().baris = Some((i, awal, true));
        if let Some(t) = os.tasks.get_mut(i) {
            logika::atur(&mut os.prefs.kv, t, logika::geser(awal, dx as f32 / SKALA));
        }
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        os.simpanan::<Tarik>().baris.take().is_some_and(|b| b.2)
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        match aksi {
            Aksi::Tasks(A::Baris(i)) => {
                if let Some(t) = os.tasks.get_mut(i as usize) {
                    let p = if t.done { 0 } else { 100 };
                    logika::atur(&mut os.prefs.kv, t, p);
                }
            }
            Aksi::Tasks(A::Tambah) => os.isi_formulir(Formulir {
                selesai: "Add",
                ..Formulir::baru("New task", kolom(String::new()), |os, f| {
                    os.tasks.push(TaskEntry { text: f.kolom[0].isi.trim().to_string(), done: false });
                })
            }),
            Aksi::Tasks(A::Bersih) => {
                let semula = os.tasks.clone();
                os.tasks.retain(|t| !t.done);
                let n = semula.len() - os.tasks.len();
                os.urungkan(format!("{n} done task{} removed", if n == 1 { "" } else { "s" }), move |os| os.tasks = semula);
            }
            _ => {}
        }
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        if os.simpanan::<Tarik>().baris.is_none_or(|b| b.2) {
            return false;
        }
        let Some(Aksi::Tasks(A::Baris(i))) = os.ditahan(|a| matches!(a, Aksi::Tasks(A::Baris(_)))) else { return false };
        os.simpanan::<Tarik>().baris = None;
        lembar_tugas(os, i as usize);
        true
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        os.dispatch(MiniAction::OpenApp(MiniAppId::Tasks));
        os.tasks.clear();
        os.prefs.kv.remove(logika::KUNCI);
        for (nama, p) in [
            ("Port the timer to Rust", 60),
            ("Test gestures on the phone", 30),
            ("Back up the kernel source", 100),
            ("Buy a USB cable", 0),
            ("Write the design system", 80),
        ] {
            let mut t = crate::mini::state::TaskEntry { text: nama.into(), done: false };
            logika::atur(&mut os.prefs.kv, &mut t, p);
            os.tasks.push(t);
        }
    }
}

#[cfg(test)]
mod uji {
    use std::thread::sleep;
    use std::time::Duration;

    use super::{Aksi, A};
    use crate::apps::layar::FormulirAksi as F;
    use crate::apps::tasks::persen;
    use crate::mini::kadar_tests::Hp;
    use crate::mini::keyboard::Key;
    use crate::mini::state::{MiniAction, MiniAppId};
    use crate::PointerEvent as P;

    #[test]
    fn tasks_dari_sentuhan() {
        let mut hp = Hp::baru("tasks");
        hp.os.tasks.clear();
        hp.os.dispatch(MiniAction::OpenApp(MiniAppId::Tasks));
        hp.diam();
        hp.ketuk(Aksi::Tasks(A::Tambah));
        hp.ketuk(Aksi::Formulir(F::Isi(0)));
        for c in "beli kopi".chars() {
            hp.os.press_key(if c == ' ' { Key::Space } else { Key::Char(c) });
        }
        hp.os.close_keyboard();
        hp.diam();
        hp.ketuk(Aksi::Formulir(F::Simpan));
        assert_eq!(hp.os.tasks.len(), 1);
        let baca = |hp: &Hp| persen(&hp.os.prefs.kv, &hp.os.tasks[0]);
        // geser 192 px layar = 96 px CSS = +30%
        let (x, y) = hp.os.debug_kadar(Aksi::Tasks(A::Baris(0))).unwrap();
        hp.geser((200, y), (392, y));
        assert_eq!(baca(&hp), 30);
        hp.ketuk(Aksi::Tasks(A::Baris(0)));
        assert_eq!(baca(&hp), 100);
        hp.ketuk(Aksi::Tasks(A::Bersih));
        assert!(hp.os.tasks.is_empty());
        hp.os.dispatch(MiniAction::Undo);
        hp.diam();
        assert_eq!(baca(&hp), 100);
        // tahan = lembar Rename / Delete, bisa diurungkan
        hp.os.handle_event(P::Down { x, y });
        sleep(Duration::from_millis(540));
        hp.diam();
        hp.os.handle_event(P::Up { x, y });
        assert!(hp.os.modal.is_some() && baca(&hp) == 100);
        hp.os.dispatch(MiniAction::ModalItem(1));
        assert!(hp.os.tasks.is_empty());
        hp.os.dispatch(MiniAction::Undo);
        assert_eq!(hp.os.tasks.len(), 1);
    }
}
