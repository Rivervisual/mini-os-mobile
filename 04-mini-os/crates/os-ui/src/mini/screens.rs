//! Jadwal alarm, tanggal, dan aksi Calendar, izin Camera, serta lembar bagikan.

use std::time::Instant;

use mini_ui_kit::MiniIcon;

use super::modal::{pilihan, ModalKind};
use super::state::{MiniAction, MiniAppId, ScreenAct};
use super::{system, MiniOs};

#[derive(Default)]
pub(super) struct System {
    /// Izin kamera "Only this time".
    pub(super) camera_once: bool,
    /// Menit (epoch / 60) terakhir alarm berbunyi, supaya tidak berulang dalam semenit.
    pub(super) last_rung: u64,
    pub(super) snooze_until: Option<Instant>,
    /// 0 = bulan ini.
    pub month_offset: i32,
    pub day: u32,
    /// Mode rentang: (awal, akhir), 0 = belum dipilih.
    pub range: Option<(u32, u32)>,
    pub share: String,
}

/// Hari sejak 1970-01-01 untuk tanggal 1 bulan `month` (1..=12).
fn days_to_month_start(year: i64, month: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = i64::from((month + 9) % 12);
    let doy = (153 * mp + 2) / 5;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// (tahun, bulan, kolom tanggal 1 dengan 0 = Senin, jumlah hari) untuk `offset` bulan dari `today`.
pub(super) fn month_of(today: (i64, u32, u32), offset: i32) -> (i64, u32, u32, u32) {
    let index = today.0 * 12 + i64::from(today.1) - 1 + i64::from(offset);
    let (year, month) = (index.div_euclid(12), index.rem_euclid(12) as u32 + 1);
    let start = days_to_month_start(year, month);
    let next = if month == 12 { days_to_month_start(year + 1, 1) } else { days_to_month_start(year, month + 1) };
    // 1970-01-01 hari Kamis, kolom ke-3 bila Senin = 0.
    (year, month, (start + 3).rem_euclid(7) as u32, (next - start) as u32)
}

impl MiniOs {
    pub(super) fn local_secs(&self) -> i64 {
        system::epoch_secs() as i64 + i64::from(self.prefs.tz_hours) * 3600
    }

    pub(super) fn today(&self) -> (i64, u32, u32) {
        system::civil_from_days(self.local_secs().div_euclid(86_400))
    }

    /// Dipanggil tiap detik.
    pub(super) fn check_alarms(&mut self) -> bool {
        if self.alarm_berbunyi() {
            return false;
        }
        let secs = self.local_secs().rem_euclid(86_400) as u64;
        let (hour, minute) = ((secs / 3600) as u8, (secs / 60 % 60) as u8);
        let stamp = system::epoch_secs() / 60;
        let hari = self.hari_ini();
        let due = (0..4).find(|&i| {
            self.prefs.alarms[i].is_some_and(|a| a.on && a.hour == hour && a.minute == minute) && self.opsi_alarm(i).pada(hari)
        });
        let snoozed = self.system.snooze_until.is_some_and(|at| Instant::now() >= at);
        if !(snoozed || due.is_some() && self.system.last_rung != stamp) {
            return false;
        }
        self.system.last_rung = stamp;
        let mut nama = String::new();
        if let Some(i) = due {
            let opsi = self.opsi_alarm(i);
            if let Some(a) = self.prefs.alarms[i].as_mut().filter(|_| opsi.hari == 0) {
                // tanpa hari yang dipilih: berbunyi sekali saja
                a.on = false;
            }
            nama = opsi.nama;
        }
        self.ring(format!("{hour:02}:{minute:02}"), nama);
        true
    }

    /// "Thursday, December 24".
    pub(super) fn tanggal_panjang(&self) -> String {
        let (_, bulan, hari) = self.today();
        let nama = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"][self.hari_ini() as usize];
        format!("{nama}, {} {hari}", crate::apps::calendar::BULAN[bulan as usize - 1])
    }

    /// Simpan pesan keluar ke percakapan nomor itu; benar-benar terkirim sesudah ada modem.
    pub(super) fn kirim_pesan(&mut self, nomor: &str, teks: &str) {
        let siapa = self.nama_nomor(nomor).unwrap_or_else(|| nomor.to_string());
        let mut utas = crate::apps::pesan::baca(&self.prefs.kv);
        crate::apps::pesan::tambah(&mut utas, &siapa, true, teks);
        crate::apps::pesan::simpan(&mut self.prefs.kv, &utas);
        self.show_toast("Sends when there is a modem");
    }

    /// Lembar bagikan untuk sepotong teks.
    pub(super) fn bagikan(&mut self, judul: &str, teks: String) {
        self.system.share = teks;
        let items = vec![
            pilihan(MiniIcon::Copy, "Copy text", MiniAction::Screen(ScreenAct::ShareCopy)),
            pilihan(MiniIcon::Tasks, "Add to Tasks", MiniAction::Screen(ScreenAct::ShareTask)),
        ];
        self.open_modal(ModalKind::Share { title: judul.into(), items });
    }

    pub(super) fn screen_action(&mut self, act: ScreenAct) {
        use ScreenAct as S;
        match act {
            S::Month(delta) => {
                self.system.month_offset += i32::from(delta);
                self.system.day = 0;
                self.system.range = self.system.range.map(|_| (0, 0));
            }
            S::Day(d) => {
                let d = u32::from(d);
                match self.system.range.as_mut() {
                    // Ketukan ketiga memulai rentang baru.
                    Some(r) if r.0 == 0 || r.1 != 0 => *r = (d, 0),
                    Some(r) => *r = (r.0.min(d), r.0.max(d)),
                    None => self.system.day = d,
                }
            }
            S::AllowCamera => self.prefs.camera = Some(true),
            S::DenyCamera => self.prefs.camera = Some(false),
            S::AllowCameraOnce => self.system.camera_once = true,
            S::AskCamera => self.ask_camera(),
            S::ShareNote => {
                if self.note.is_empty() {
                    self.show_toast("The note is empty");
                    return;
                }
                self.bagikan("Share note", self.note.clone());
            }
            S::ShareCopy => {
                self.clipboard = std::mem::take(&mut self.system.share);
                self.show_toast("Copied");
            }
            S::ShareTask => {
                let first: String = self.system.share.lines().next().unwrap_or("").chars().take(60).collect();
                self.new_task = first;
                self.add_task();
                self.show_toast("Added to Tasks");
            }
            S::NoteFromFile => {
                if let Some(p) = self.berkas_dibuka().map(|p| p.to_path_buf()) {
                    self.catatan_dari_berkas(&p);
                }
            }
        }
    }

    /// Buat catatan dari isi berkas teks.
    pub(super) fn catatan_dari_berkas(&mut self, path: &std::path::Path) {
        // Hanya berkas teks kecil; sisanya tidak masuk akal di catatan 500 karakter.
        let mut head = [0u8; 4096];
        let read = std::fs::File::open(path).and_then(|mut f| std::io::Read::read(&mut f, &mut head));
        let text = read.ok().map(|n| String::from_utf8_lossy(&head[..n]).replace('\r', ""));
        match text.filter(|t| !t.contains('\0')) {
            Some(text) => {
                self.dispatch(MiniAction::OpenApp(MiniAppId::Notes));
                self.catatan_baru(&text);
            }
            None => self.show_toast("That is not a text file"),
        }
    }

    fn ask_camera(&mut self) {
        self.open_modal(ModalKind::Permission {
            title: "Allow Camera?".into(),
            message: "Camera wants to use the camera of this phone. You can change this later in the Camera app.".into(),
        });
    }

    pub(super) fn app_opened(&mut self, app: MiniAppId) {
        if app == MiniAppId::Camera && self.prefs.camera.is_none() && !self.system.camera_once {
            self.ask_camera();
        }
        if app == MiniAppId::Calendar {
            self.system.month_offset = 0;
            self.system.day = 0;
            self.system.range = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::month_of;

    #[test]
    fn month_grid_math() {
        // 1 Desember 2026 hari Selasa; Februari 2028 kabisat.
        assert_eq!(month_of((2026, 12, 23), 0), (2026, 12, 1, 31));
        assert_eq!(month_of((2026, 12, 23), 1), (2027, 1, 4, 31));
        assert_eq!(month_of((2028, 1, 31), 1), (2028, 2, 1, 29));
    }
}
