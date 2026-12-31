//! Panel cepat: empat tombol dan notifikasi dalam satu halaman, lalu semua tombol, lalu mode atur.
//! Tarik turun sekali membukanya, tarik lagi menampilkan semua tombol, geser naik menutup.
use mini_ui_kit::MiniIcon as I;
use mini_view::SKALA;
use os_hal::service::HwCommand;

use super::{Aksi, Jembatan, BATAS_KETUK};
use crate::apps::layar::{panel, PanelAksi as A, PanelBaris, PanelData, PanelEmpat, PanelLain, PanelPenuh, PanelSel};
use crate::canvas::Backbuffer;
use crate::mini::notify::Note;
use crate::mini::state::{MiniAction, MiniAppId};
use crate::mini::system::epoch_secs;
use crate::mini::MiniOs;

pub(super) struct L;

const NAMA: &str = "panel";
const KUNCI: &str = "panel.tombol";
const PALING_SEDIKIT: usize = 4;
const PALING_BANYAK: usize = 12;
/// Kisi mode atur, px CSS.
const TINGGI_SEL: f32 = 72.0;
const JARAK: f32 = 6.0;
const TINGGI_PAPAN: f32 = 228.0;

/// (kunci tersimpan, ikon, nama). Delapan pertama + FSR terpasang dari awal.
const TOMBOL: [(&str, I, &str); 13] = [
    ("Wifi", I::Wifi, "Wi-Fi"), ("Bluetooth", I::Bluetooth, "Bluetooth"), ("Flashlight", I::Flashlight, "Torch"), ("Focus", I::Focus, "Focus"),
    ("RotateLock", I::RotateLock, "Rotation"), ("Airplane", I::Airplane, "Flight"), ("BatterySaver", I::BatterySaver, "Saver"), ("Settings", I::Settings, "Settings"),
    ("Screenshot", I::Scan, "Screenshot"), ("Timer", I::Timer, "Timer"), ("Lock", I::Lock, "Lock"), ("Calculator", I::Calculator, "Calculator"),
    ("Fsr", I::Layers, "FSR"),
];

#[derive(Clone, Copy, PartialEq)]
enum Tarik {
    /// Kadar terang atau suara, dan nilainya saat jari turun.
    Terang(i32),
    Suara(i32),
    /// Notifikasi `id` ditarik ke samping; sisa lebarnya 0..1.
    Baris(u32, f32),
    /// Tombol di mode atur: indeks, geseran (px CSS), dan tempat jari (px layar).
    Tombol(usize, (f32, f32), (i32, i32)),
    /// Halamannya sendiri ditarik tegak, px layar.
    Halaman(i32),
}

/// Keadaan sementara panel.
#[derive(Default)]
pub(in crate::mini) struct Panel {
    luas: bool,
    ubah: bool,
    pilih: usize,
    /// Tumpukan notifikasi yang terbuka.
    grup: Option<MiniAppId>,
    tarik: Option<Tarik>,
}

fn pasangan(os: &MiniOs) -> Vec<usize> {
    match os.prefs.kv.get(KUNCI) {
        Some(s) => s.split(',').filter_map(|k| TOMBOL.iter().position(|t| t.0 == k)).collect(),
        None => vec![0, 1, 2, 3, 4, 5, 6, 7, 12],
    }
}

fn simpan(os: &mut MiniOs, isi: &[usize]) {
    let s: Vec<&str> = isi.iter().map(|&i| TOMBOL[i].0).collect();
    os.prefs.kv.insert(KUNCI.into(), s.join(","));
}

/// (ikon, nama, menyala) tombol ke-`t`.
fn tombol(os: &MiniOs, t: usize) -> (I, String, bool) {
    let (kunci, ikon, nama) = TOMBOL[t];
    let nyala = match kunci {
        "Wifi" => os.wifi,
        "Bluetooth" => os.bt,
        "Flashlight" => os.flashlight,
        "Focus" => os.focus,
        "RotateLock" => os.opsi("rotasi", 1) != 0,
        "Airplane" => os.airplane,
        "BatterySaver" => os.opsi("hemat", 0) != 0,
        "Fsr" => os.fsr_mode() != "off",
        _ => false,
    };
    match kunci {
        "Wifi" if nyala => (ikon, os.hw.wifi_connected_ssid.clone().unwrap_or_else(|| nama.into()), true),
        "Wifi" => (I::WifiOff, "Wi-Fi off".into(), false),
        "Fsr" => {
            let label = match os.fsr_mode() {
                "3tap" => "FSR 3tap",
                "ultra" => "FSR Ultra",
                _ => "FSR Off",
            };
            (ikon, label.into(), nyala)
        }
        _ => (ikon, nama.into(), nyala),
    }
}

/// Notifikasi dikelompokkan menurut app; kelompok yang terbaru di depan.
fn kelompok(list: &[Note]) -> Vec<Vec<&Note>> {
    let mut g: Vec<Vec<&Note>> = Vec::new();
    for n in list {
        match g.iter_mut().find(|x| x[0].app == n.app) {
            Some(x) => x.push(n),
            None => g.push(vec![n]),
        }
    }
    g
}

fn baris(list: &[Note], buka: Option<MiniAppId>, tarik: Option<Tarik>, kini: u64) -> Vec<PanelBaris> {
    let mut hasil = Vec::new();
    for g in kelompok(list) {
        let (banyak, terbuka) = (g.len() > 1, buka == Some(g[0].app));
        let satu = |n: &Note, tumpuk: bool| {
            let menit = kini.saturating_sub(n.sejak) / 60;
            let sisa = match tarik {
                Some(Tarik::Baris(id, s)) if id == n.id => s,
                _ => 1.0,
            };
            PanelBaris {
                id: n.id as f32,
                kepala: false,
                tumpuk,
                satu: !tumpuk,
                ikon: n.icon,
                judul: n.title.clone(),
                body: n.body.clone(),
                waktu: if menit < 60 { format!("{menit} min") } else { format!("{} h", menit / 60) },
                lagi: if tumpuk { format!("+{} more", g.len() - 1) } else { String::new() },
                // penuh = baru, surut dalam 12 jam
                isi: (1.0 - menit as f32 / 720.0).clamp(0.0, 1.0) * sisa,
                alfa: if sisa < 1.0 { 0.35 + sisa * 0.65 } else { 1.0 },
            }
        };
        if banyak && !terbuka {
            hasil.push(satu(g[0], true));
            continue;
        }
        if banyak {
            let judul = format!("{}, {} notifications", g[0].app.title(), g.len());
            hasil.push(PanelBaris { kepala: true, satu: false, judul, ..satu(g[0], false) });
        }
        hasil.extend(g.iter().map(|n| satu(n, false)));
    }
    hasil
}

/// Sudut kiri atas sel ke-`i` di papan atur selebar `lebar`, dan lebar selnya, px CSS.
fn sel(i: usize, lebar: f32) -> (f32, f32, f32) {
    let w = (lebar - 3.0 * JARAK) / 4.0;
    ((i % 4) as f32 * (w + JARAK), (i / 4) as f32 * (TINGGI_SEL + JARAK), w)
}

/// Sel di bawah titik `(x, y)` px layar.
fn sel_di(x: i32, y: i32, lebar: f32, n: usize) -> Option<usize> {
    let (x, y) = (x as f32 / SKALA - 12.0, y as f32 / SKALA - 104.0);
    (0..n).find(|&i| {
        let (kx, ky, w) = sel(i, lebar);
        x >= kx && x <= kx + w && y >= ky && y <= ky + TINGGI_SEL
    })
}

fn data(os: &MiniOs) -> PanelData {
    let bawaan = Panel::default();
    let p = os.kadar_simpanan_baca::<Panel>().unwrap_or(&bawaan);
    let isi = pasangan(os);
    let n = os.notes.list.len();
    let net = if os.wifi { os.hw.wifi_connected_ssid.as_ref().map_or("Wi-Fi on".into(), |s| format!("on {s}")) } else { "Wi-Fi off".to_string() };
    let lebar = os.width as f32 / SKALA - 24.0;
    let pilih = p.pilih.min(isi.len().saturating_sub(1));
    let mut petak: Vec<PanelSel> = isi
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let (x, y, w) = sel(i, lebar);
            let (dx, dy) = match p.tarik {
                Some(Tarik::Tombol(j, d, _)) if j == i => d,
                _ => (0.0, 0.0),
            };
            PanelSel { i: i as f32, x: (x + dx) / lebar, y: (y + dy) / TINGGI_PAPAN, w: w / lebar, pilih: i == pilih, utama: i < 4, ikon: TOMBOL[t].1, nama: TOMBOL[t].2.into() }
        })
        .collect();
    // yang terpilih, lalu yang ditarik, digambar paling atas
    let ditarik = match p.tarik {
        Some(Tarik::Tombol(j, ..)) => j as f32,
        _ => -1.0,
    };
    petak.sort_by_key(|s| (s.i == ditarik, s.pilih));
    let lain: Vec<PanelLain> = (0..TOMBOL.len()).filter(|t| !isi.contains(t)).map(|t| PanelLain { i: t as f32, nama: TOMBOL[t].2.into() }).collect();
    PanelData {
        ringkas: !p.luas && !p.ubah,
        luas: p.luas && !p.ubah,
        ubah: p.ubah,
        tinggi: os.height as f32 / SKALA - 98.0,
        judul: if n > 0 { format!("{n} waiting") } else { "Nothing waiting".into() },
        ket: os.hw.battery.as_ref().map_or(net.clone(), |b| format!("{}% battery, {net}", b.capacity_pct)),
        empat: isi.iter().take(4).map(|&t| { let (ikon, nama, on) = tombol(os, t); PanelEmpat { i: t as f32, ikon, nama, on } }).collect(),
        penuh: isi.iter().map(|&t| { let (ikon, nama, on) = tombol(os, t); PanelPenuh { i: t as f32, ikon, nama, on } }).collect(),
        baris: baris(&os.notes.list, p.grup, p.tarik, epoch_secs()),
        kosong: n == 0,
        ada: n > 0,
        focus: os.focus,
        lonceng: if os.focus { I::BellOff } else { I::Bell },
        teks_focus: if os.focus { "Focus is on" } else { "Turn on Focus" }.into(),
        bri_isi: os.prefs.brightness as f32 / 100.0,
        bri_angka: os.prefs.brightness.to_string(),
        vol_isi: os.prefs.volume as f32 / 100.0,
        vol_angka: os.prefs.volume.to_string(),
        sel: petak,
        ada_lain: !lain.is_empty(),
        lain,
    }
}

impl MiniOs {
    pub(in crate::mini) fn panel_terbuka(&self) -> bool {
        self.di_atas(NAMA)
    }

    /// Tarik dari atas membuka panel; sekali lagi menutupnya.
    pub(in crate::mini) fn buka_panel(&mut self) {
        if self.panel_terbuka() {
            return self.tutup_layar(NAMA);
        }
        // tidak di atas lock screen, alarm, panggilan, setup
        if self.locked || self.pin.is_some() || self.tertutup() {
            return;
        }
        *self.simpanan::<Panel>() = Panel::default();
        // yang sedang melayang sudah terlihat di daftar
        self.notes.heads_up = None;
        self.buka_layar(NAMA);
    }

    fn tekan_tombol_panel(&mut self, t: usize) {
        use MiniAction as M;
        let Some(&(kunci, ..)) = TOMBOL.get(t) else { return };
        let balik = |n: u32| 1 - n.min(1);
        match kunci {
            "Wifi" => self.dispatch(M::ToggleWifi),
            "Bluetooth" => self.dispatch(M::ToggleBt),
            "Flashlight" => self.dispatch(M::ToggleFlashlight),
            "Focus" => self.dispatch(M::ToggleFocus),
            "Airplane" => self.dispatch(M::ToggleAirplane),
            "RotateLock" => self.dispatch(M::Opsi("rotasi", balik(self.opsi("rotasi", 1)))),
            "BatterySaver" => self.dispatch(M::Opsi("hemat", balik(self.opsi("hemat", 0)))),
            "Fsr" => {
                let next = match self.fsr_mode() {
                    "off" => "3tap",
                    "3tap" => "ultra",
                    _ => "off",
                };
                self.set_fsr_mode(next);
            }
            "Screenshot" => {
                // panelnya sendiri tidak ikut terpotret
                self.tutup_layar(NAMA);
                self.tangkap_layar();
            }
            _ => {
                self.tutup_layar(NAMA);
                match kunci {
                    "Settings" => self.dispatch(M::OpenApp(MiniAppId::Settings)),
                    "Timer" => self.dispatch(M::OpenApp(MiniAppId::Clock)),
                    "Calculator" => self.dispatch(M::OpenApp(MiniAppId::Calculator)),
                    _ => self.dispatch(M::Lock),
                }
            }
        }
    }

    fn buang_tombol(&mut self, i: usize) {
        let mut isi = pasangan(self);
        if isi.len() <= PALING_SEDIKIT {
            return self.show_toast("Keep at least four");
        }
        if i >= isi.len() {
            return;
        }
        let t = isi.remove(i);
        simpan(self, &isi);
        self.simpanan::<Panel>().pilih = i.saturating_sub(1);
        self.urungkan(format!("{} removed", TOMBOL[t].2), move |os| {
            let mut isi = pasangan(os);
            if !isi.contains(&t) {
                isi.insert(i.min(isi.len()), t);
                simpan(os, &isi);
            }
        });
    }

    fn tambah_tombol(&mut self, t: usize) {
        let mut isi = pasangan(self);
        if isi.len() >= PALING_BANYAK {
            return self.show_toast("Twelve controls at most");
        }
        if t < TOMBOL.len() && !isi.contains(&t) {
            isi.push(t);
            simpan(self, &isi);
            self.simpanan::<Panel>().pilih = isi.len() - 1;
        }
    }
}

impl Jembatan for L {
    fn aktif(&self, os: &MiniOs) -> bool {
        os.panel_terbuka()
    }
    fn lapisan(&self) -> u8 {
        2
    }
    fn gambar(&self, os: &mut MiniOs, bb: &mut Backbuffer) {
        let d = data(os);
        os.pasang(bb, panel(&d), (0.0, 1.0), Aksi::Panel);
    }
    fn turun(&self, os: &mut MiniOs, aksi: Option<Aksi>, _x: i32) {
        os.simpanan::<Panel>().tarik = match aksi {
            Some(Aksi::Panel(A::Terang)) => Some(Tarik::Terang(os.prefs.brightness)),
            Some(Aksi::Panel(A::Suara)) => Some(Tarik::Suara(os.prefs.volume)),
            _ => None,
        };
    }
    fn geser(&self, os: &mut MiniOs, aksi: Option<Aksi>, x: i32, dx: i32, dy: i32) -> bool {
        let tarik = os.simpanan::<Panel>().tarik;
        let kadar = |awal: i32, min: i32| (awal as f32 - dy as f32 / SKALA / 2.5).round().clamp(min as f32, 100.0) as i32;
        match tarik {
            Some(Tarik::Terang(awal)) => {
                let baru = kadar(awal, 10);
                if os.hw.backlight.is_some() && (baru - os.prefs.brightness).abs() >= 3 {
                    os.send_hw(HwCommand::SetBrightness(baru as u8));
                }
                os.prefs.brightness = baru;
                return true;
            }
            Some(Tarik::Suara(awal)) => {
                os.prefs.volume = kadar(awal, 0);
                return true;
            }
            None if dx.abs().max(dy.abs()) <= BATAS_KETUK => return false,
            _ => {}
        }
        let y = os.press.map_or(0, |p| p.1) + dy;
        let (gulir, maks) = os.gulir_kadar().unwrap_or((0, 0));
        let p = os.simpanan::<Panel>();
        p.tarik = Some(match (tarik, aksi) {
            (Some(Tarik::Baris(id, _)), _) | (None, Some(Aksi::Panel(A::Buka(id) | A::Grup(id)))) if tarik.is_some() || dx.abs() > dy.abs() => {
                Tarik::Baris(id, (1.0 + dx as f32 / SKALA / 160.0).clamp(0.0, 1.0))
            }
            (_, Some(Aksi::Panel(A::Pegang(i)))) if p.ubah => Tarik::Tombol(i as usize, (dx as f32 / SKALA, dy as f32 / SKALA), (x, y)),
            // hanya di ujung gulirannya; selain itu gerakan tegak menggulir daftar
            (Some(Tarik::Halaman(_)), _) => Tarik::Halaman(dy),
            (None, _) if !p.ubah && dy.abs() > dx.abs() && (if dy > 0 { gulir <= 0 } else { gulir >= maks }) => Tarik::Halaman(dy),
            _ => return false,
        });
        true
    }
    fn lepas(&self, os: &mut MiniOs) -> bool {
        let Some(t) = os.simpanan::<Panel>().tarik.take() else { return false };
        match t {
            Tarik::Terang(_) if os.hw.backlight.is_some() => os.send_hw(HwCommand::SetBrightness(os.prefs.brightness as u8)),
            Tarik::Terang(_) => {}
            // `amixer` mahal: kirim hanya saat jari dilepas.
            Tarik::Suara(_) => os.send_hw(HwCommand::SetVolume(os.prefs.volume as u8)),
            Tarik::Baris(id, sisa) if sisa <= 0.3 => {
                os.remove_note(id);
                let buka = os.simpanan::<Panel>().grup;
                if buka.is_some_and(|a| !os.notes.list.iter().any(|n| n.app == a)) {
                    os.simpanan::<Panel>().grup = None;
                }
            }
            Tarik::Baris(..) => {}
            Tarik::Tombol(i, _, (x, y)) => {
                let mut isi = pasangan(os);
                let lebar = os.width as f32 / SKALA - 24.0;
                if let Some(j) = sel_di(x, y, lebar, isi.len()).filter(|&j| j != i && i < isi.len()) {
                    let t = isi.remove(i);
                    isi.insert(j, t);
                    simpan(os, &isi);
                    os.simpanan::<Panel>().pilih = j;
                }
            }
            Tarik::Halaman(dy) => {
                let dy = dy as f32 / SKALA;
                if dy < -50.0 {
                    os.tutup_layar(NAMA);
                } else if dy > 55.0 {
                    os.simpanan::<Panel>().luas = true;
                    os.kadar_gulir = 0.0;
                }
            }
        }
        true
    }
    fn tahan(&self, os: &mut MiniOs) -> bool {
        if os.ditahan(|a| matches!(a, Aksi::Panel(A::Tombol(_)))).is_none() {
            return false;
        }
        os.kadar_gulir = 0.0;
        *os.simpanan::<Panel>() = Panel { luas: true, ubah: true, ..Default::default() };
        true
    }
    fn ketuk(&self, os: &mut MiniOs, aksi: Aksi) {
        let Aksi::Panel(a) = aksi else { return };
        match a {
            A::Tombol(t) => os.tekan_tombol_panel(t as usize),
            A::Semua | A::Ringkas => {
                os.simpanan::<Panel>().luas = a == A::Semua;
                os.kadar_gulir = 0.0;
            }
            A::Atur => {
                let p = os.simpanan::<Panel>();
                (p.ubah, p.pilih) = (true, 0);
            }
            A::Selesai => os.simpanan::<Panel>().ubah = false,
            A::Pegang(i) => os.simpanan::<Panel>().pilih = i as usize,
            A::Buang(i) => os.buang_tombol(i as usize),
            A::Tambah(t) => os.tambah_tombol(t as usize),
            A::Focus => os.dispatch(MiniAction::ToggleFocus),
            A::Bersih => {
                os.clear_notes();
                os.simpanan::<Panel>().grup = None;
                os.kadar_gulir = 0.0;
            }
            A::Grup(id) => {
                let app = os.notes.list.iter().find(|n| n.id == id).map(|n| n.app);
                let p = os.simpanan::<Panel>();
                p.grup = if p.grup == app { None } else { app };
            }
            A::Buka(id) => {
                os.tutup_layar(NAMA);
                os.open_note(id);
            }
            A::Daya => {
                os.tutup_layar(NAMA);
                os.open_power_menu();
            }
            A::Terang | A::Suara => {}
        }
    }
    fn tutup(&self, os: &mut MiniOs) {
        *os.simpanan::<Panel>() = Panel::default();
    }
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, keadaan: &str) {
        os.locked = false;
        (os.wifi, os.bt, os.focus) = (true, false, false);
        (os.prefs.brightness, os.prefs.volume) = (70, 55);
        os.debug_hardware(|hw| {
            hw.battery = Some(os_hal::power::BatteryStatus { name: "battery".into(), capacity_pct: 64, status: String::new(), charging: false });
            hw.wifi_connected_ssid = Some("Rumah".into());
        });
        if keadaan != "kosong" {
            let kini = epoch_secs();
            for (app, ikon, judul, isi, menit) in [
                (MiniAppId::SystemInfo, I::Memory, "Closed Chess to free 120 MB", "It was idle for 40 minutes", 610),
                (MiniAppId::Browser, I::Globe, "Alerts blocked", "A site asked to send you news", 505),
                (MiniAppId::Browser, I::Globe, "msm8937-dtsi.zip", "Download finished, 3 MB", 320),
                (MiniAppId::Browser, I::Globe, "kernel-4.9-source.zip", "Download finished, 184 MB", 190),
                (MiniAppId::Tasks, I::Tasks, "Test gestures on the phone", "Due today at 17:30", 6),
                (MiniAppId::Phone, I::Phone, "Ayu Lestari", "Missed call, rang for 20 seconds", 44),
            ] {
                os.notify(app, judul, isi);
                let n = &mut os.notes.list[0];
                (n.icon, n.sejak) = (ikon, kini - menit * 60);
            }
        }
        os.buka_panel();
        let p = os.simpanan::<Panel>();
        p.luas = matches!(keadaan, "semua" | "atur");
        p.ubah = keadaan == "atur";
        p.grup = (keadaan == "tumpuk").then_some(MiniAppId::Browser);
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::mini::kadar_tests::Hp;

    fn titik(hp: &Hp, a: A) -> (i32, i32) {
        hp.os.debug_kadar(Aksi::Panel(a)).unwrap_or_else(|| panic!("{a:?} tidak ada"))
    }

    #[test]
    fn panel_notifikasi_ditumpuk_digeser_dan_dibersihkan() {
        let mut hp = Hp::baru("panel-notif");
        for (app, t) in [(MiniAppId::Tasks, "a"), (MiniAppId::Clock, "b"), (MiniAppId::Clock, "c")] {
            hp.os.notify(app, t, "isi");
        }
        hp.geser((360, 8), (360, 400));
        assert!(hp.os.panel_terbuka());
        let id = hp.os.notes.list[0].id;
        assert!(hp.os.debug_kadar(Aksi::Panel(A::Buka(id))).is_none(), "tumpukan masih tertutup");
        hp.ketuk(Aksi::Panel(A::Grup(id)));
        let (x, y) = titik(&hp, A::Buka(id));
        hp.geser((x, y), (x - 100, y));
        assert_eq!(hp.os.notes.list.len(), 3, "tarikan pendek kembali");
        hp.geser((x + 200, y), (x - 100, y));
        assert_eq!(hp.os.notes.list.len(), 2);
        hp.ketuk(Aksi::Panel(A::Focus));
        assert!(hp.os.focus);
        hp.ketuk(Aksi::Panel(A::Bersih));
        assert!(hp.os.notes.list.is_empty() && hp.os.panel_terbuka());
        hp.geser((360, 700), (360, 500));
        assert!(!hp.os.panel_terbuka(), "geser naik menutup");
    }

    #[test]
    fn panel_tombol_diatur_dan_kadar_ditarik() {
        let mut hp = Hp::baru("panel-atur");
        hp.os.dispatch(MiniAction::ToggleQs);
        hp.diam();
        hp.geser((360, 700), (360, 900));
        assert!(hp.os.simpanan::<Panel>().luas, "tarik lagi: semua tombol");
        hp.os.prefs.volume = 50;
        let (x, y) = titik(&hp, A::Suara);
        hp.geser((x, y), (x, y - 100));
        assert_eq!(hp.os.prefs.volume, 70);
        hp.ketuk(Aksi::Panel(A::Atur));
        let (dari, ke) = (titik(&hp, A::Pegang(1)), titik(&hp, A::Pegang(5)));
        hp.geser(dari, ke);
        assert_eq!(pasangan(&hp.os), [0, 2, 3, 4, 5, 1, 6, 7, 12]);
        hp.ketuk(Aksi::Panel(A::Buang(5)));
        assert_eq!(pasangan(&hp.os).len(), 8);
        hp.os.dispatch(MiniAction::Undo);
        hp.diam();
        assert_eq!(pasangan(&hp.os), [0, 2, 3, 4, 5, 1, 6, 7, 12]);
        hp.ketuk(Aksi::Panel(A::Tambah(11)));
        hp.ketuk(Aksi::Panel(A::Selesai));
        hp.ketuk(Aksi::Panel(A::Tombol(11)));
        assert_eq!(hp.os.active_app, Some(MiniAppId::Calculator));
        assert!(!hp.os.panel_terbuka());
    }
}
