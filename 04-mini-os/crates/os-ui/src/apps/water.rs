//! Logika Water dengan fisika gelombang penuh layar (0%..100%), kemiringan gravitasi
//! 90° dari accelerometer, impuls gyro, dan partikel cipratan air. Tidak menggambar.
use std::collections::BTreeMap;
use std::time::Instant;

use super::gerak::Gerak;
use super::layar::{WaterData, WaterTanda, WaterTetes};

/// Target bawaan; yang dipilih pengguna dibaca `target`.
pub const TARGET: u32 = 8;
pub const KUNCI_TARGET: &str = "water.target";
const KUNCI_MINGGU: &str = "water.minggu";
const COLS: usize = 25;
const MAX_DROPS: usize = 12;
const TAU: f32 = std::f32::consts::TAU;

pub fn target(kv: &BTreeMap<String, String>) -> u32 {
    kv.get(KUNCI_TARGET).and_then(|v| v.parse().ok()).unwrap_or(TARGET).clamp(1, 12)
}

/// Catat gelas `hari` (hari sejak epoch); hanya tujuh hari terakhir yang disimpan.
/// Hasil: gelas hari ini, 0 bila catatan terakhir dari hari lain.
pub fn catat(kv: &mut BTreeMap<String, String>, hari: i64, gelas: u32) -> u32 {
    let mut m = minggu(kv);
    let kini = if m.last().is_none_or(|x| x.0 == hari) { gelas } else { 0 };
    m.retain(|x| x.0 != hari && x.0 > hari - 7 && x.0 < hari);
    m.push((hari, kini));
    let teks = m.iter().map(|(h, g)| format!("{h}:{g}")).collect::<Vec<_>>().join(",");
    if kv.get(KUNCI_MINGGU) != Some(&teks) {
        kv.insert(KUNCI_MINGGU.into(), teks);
    }
    kini
}

fn minggu(kv: &BTreeMap<String, String>) -> Vec<(i64, u32)> {
    kv.get(KUNCI_MINGGU).map_or(Vec::new(), |s| s.split(',').filter_map(|x| x.split_once(':')).filter_map(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).collect())
}

/// "This week: 6, 8, 5 cups".
pub fn ringkas_minggu(kv: &BTreeMap<String, String>) -> String {
    let isi: Vec<String> = minggu(kv).iter().map(|x| x.1.to_string()).collect();
    if isi.is_empty() { String::new() } else { format!("This week: {} cups", isi.join(", ")) }
}

#[derive(Clone, Copy, Default)]
struct DropP {
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    life: f32,
}

pub struct Water {
    pub gerak: Gerak,
    pegang: Option<u32>,
    last_tick: Instant,
    phase_a: f32,
    phase_b: f32,
    pub target: u32,
    /// Kemiringan permukaan dari accelerometer (`-1.0..=1.0`, `±1` ≈ 90°).
    pub tilt: f32,
    /// Rasio komponen gravitasi vertikal (`0.0..=1.0`).
    grav_y: f32,
    /// Energi riak tambahan dari gyroscope (`0.0..=1.0`).
    pub slosh: f32,
    /// Simpangan relatif 25 kolom permukaan air (pecahan tinggi layar).
    h: [f32; COLS],
    /// Kecepatan vertikal 25 kolom permukaan air.
    v: [f32; COLS],
    /// Pembacaan gyro sebelumnya untuk impuls sudut.
    prev_gyro: f32,
    /// Cipratan tetesan air.
    drops: [DropP; MAX_DROPS],
    drop_seed: u32,
}

impl Default for Water {
    fn default() -> Self {
        Water {
            gerak: Gerak::default(),
            pegang: None,
            last_tick: Instant::now(),
            phase_a: 0.0,
            phase_b: 0.0,
            target: TARGET,
            tilt: 0.0,
            grav_y: 1.0,
            slosh: 0.0,
            h: [0.0; COLS],
            v: [0.0; COLS],
            prev_gyro: 0.0,
            drops: [DropP::default(); MAX_DROPS],
            drop_seed: 0x1337_5eed,
        }
    }
}

impl Water {
    /// Bidang penuh = 82% layar.
    fn isi(&self, gelas: u32) -> f32 {
        gelas.min(self.target) as f32 / self.target as f32 * 0.82
    }

    pub fn ubah(&mut self, gelas: &mut u32, langkah: i32) {
        let baru = gelas.saturating_add_signed(langkah).min(self.target);
        if baru != *gelas {
            self.gerak.mulai(self.gerak.isi(self.isi(*gelas)));
            *gelas = baru;
            let dir = if langkah > 0 { 0.95 } else { -0.65 };
            self.splash(12, dir);
            if langkah > 0 {
                let y = 1.0 - self.isi(*gelas);
                self.spawn_drops(6, 0.5, y, 0.55);
            }
        }
    }

    /// Suntikkan impuls riak di sekitar kolom `center` (`0..25`).
    pub fn splash(&mut self, center: usize, strength: f32) {
        for i in 0..COLS {
            let d = (i as f32 - center as f32) / 3.2;
            self.v[i] += strength * (-d * d).exp();
        }
    }

    fn next_rand(&mut self) -> f32 {
        self.drop_seed = self.drop_seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.drop_seed >> 8) as f32 / 16_777_215.0
    }

    fn spawn_drops(&mut self, count: usize, cx: f32, cy: f32, power: f32) {
        let mut spawned = 0;
        for i in 0..MAX_DROPS {
            if spawned >= count {
                break;
            }
            if self.drops[i].life > 0.0 {
                continue;
            }
            let rx = self.next_rand() - 0.5;
            let ry = self.next_rand();
            self.drops[i] = DropP {
                x: (cx + rx * 0.45).clamp(0.05, 0.95),
                y: cy.clamp(0.08, 0.92),
                vx: rx * 0.65 * (0.6 + power),
                vy: -(0.35 + ry * 0.45) * (0.6 + power),
                life: 0.75 + ry * 0.45,
            };
            spawned += 1;
        }
    }

    pub fn pegang(&mut self, gelas: u32) {
        self.pegang = Some(gelas);
    }

    /// Tarik tegak `dy` piksel CSS sejak jari turun: 512 px = satu target penuh.
    pub fn tarik(&mut self, gelas: &mut u32, dy: f32) {
        let Some(awal) = self.pegang else { return };
        self.gerak.batal();
        *gelas = (awal as f32 - dy * self.target as f32 / 512.0 + 0.5).floor().clamp(0.0, self.target as f32) as u32;
    }

    pub fn lepas(&mut self) {
        self.pegang = None;
    }

    /// Pembungkus kompatibel 1-sumbu.
    pub fn set_motion(&mut self, accel_x: f32, gyro_mag: f32) {
        let gy = (9.81 * 9.81 - accel_x * accel_x).max(0.0).sqrt();
        self.set_motion_2d(accel_x, gy, gyro_mag);
    }

    /// Terapkan vektor gravitasi 2D (`tilt_x`, `grav_y` dalam m/s²) + `gyro_mag` (rad/s).
    /// Saat HP dimiringkan 90°, permukaan air ikut berputar penuh dan menguasai layar.
    pub fn set_motion_2d(&mut self, tilt_x: f32, grav_y: f32, gyro_mag: f32) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_tick).as_secs_f32().clamp(0.0, 0.033);
        self.last_tick = now;
        let step_dt = if dt > 0.0 { dt } else { 0.016 };

        let target_tilt = (tilt_x / 9.81).clamp(-1.0, 1.0);
        let target_gy = (grav_y / 9.81).clamp(-1.0, 1.0);
        // Smoothing lebih lembut agar getaran tangan kecil tidak membuat air gugup.
        self.tilt += (target_tilt - self.tilt) * 0.18;
        self.grav_y += (target_gy - self.grav_y) * 0.18;
        if self.tilt.abs() < 0.005 && target_tilt == 0.0 {
            self.tilt = 0.0;
        }

        let gyro_clean = (gyro_mag - 0.18).max(0.0);
        let boost = (gyro_clean / 2.6).clamp(0.0, 1.0);
        if boost > self.slosh {
            self.slosh += (boost - self.slosh) * 0.45;
        } else {
            self.slosh *= 0.95;
            if self.slosh < 0.01 {
                self.slosh = 0.0;
            }
        }

        // Impuls momentum sudut + cipratan hanya saat HP digoyang/dihentak nyata.
        let gyro_delta = (gyro_clean - self.prev_gyro).clamp(-4.0, 4.0);
        self.prev_gyro = gyro_clean;
        if gyro_delta.abs() > 0.15 {
            let sign = if self.tilt >= 0.0 { 1.0 } else { -1.0 };
            for i in 0..COLS {
                let u = (i as f32 / (COLS - 1) as f32) * 2.0 - 1.0;
                self.v[i] += u * gyro_delta * 0.45 * sign;
            }
            if gyro_delta > 0.9 {
                let cx = if sign > 0.0 { 0.72 } else { 0.28 };
                self.spawn_drops(3, cx, 0.58, (gyro_delta / 2.2).clamp(0.25, 1.0));
            }
        }

        // Sudut linear (`atan2`) agar halus dari 0° sampai 90° (tidak meledak seperti `tan`).
        let angle = self.tilt.atan2(self.grav_y.abs().max(0.05));
        let angle_norm = (angle / std::f32::consts::FRAC_PI_2).clamp(-1.0, 1.0);
        let half_span = angle_norm * 0.48;

        // Pegas lebih lembut & redaman natural: air mengalir, melengkung, lalu mengayun (slosh).
        let sub_dt = step_dt * 0.5;
        let damp = (1.0 - 1.35 * sub_dt).max(0.0);
        for _ in 0..2 {
            let prev_h = self.h;
            for i in 0..COLS {
                let u = (i as f32 / (COLS - 1) as f32) * 2.0 - 1.0;
                let eq = u * half_span;
                let f_spring = (eq - prev_h[i]) * 8.0;
                let left = if i > 0 { prev_h[i - 1] } else { prev_h[i] };
                let right = if i + 1 < COLS { prev_h[i + 1] } else { prev_h[i] };
                let f_wave = (left + right - 2.0 * prev_h[i]) * 20.0;
                self.v[i] = (self.v[i] + (f_spring + f_wave) * sub_dt) * damp;
            }
            for i in 0..COLS {
                self.h[i] = (self.h[i] + self.v[i] * sub_dt).clamp(-0.75, 0.75);
            }
        }

        // Update partikel cipratan sesuai gravitasi 2D.
        let gx = self.tilt * 1.1;
        let gy = 1.6;
        for d in &mut self.drops {
            if d.life <= 0.0 {
                continue;
            }
            d.vx += gx * step_dt;
            d.vy += gy * step_dt;
            d.x += d.vx * step_dt;
            d.y += d.vy * step_dt;
            d.life -= step_dt;
            if d.x <= 0.02 || d.x >= 0.98 {
                d.vx = -d.vx * 0.5;
                d.x = d.x.clamp(0.02, 0.98);
            }
            if d.y >= 1.0 {
                d.life = 0.0;
            }
        }

        let speed = 1.0 + self.slosh * 0.8;
        self.phase_a = (self.phase_a + step_dt * speed * (1000.0 / 680.0)).rem_euclid(TAU);
        self.phase_b = (self.phase_b + step_dt * speed * (1000.0 / 960.0)).rem_euclid(TAU);
    }

    /// Permukaan air 25 titik penuh layar (`0.0` = dasar layar, `1.0` = puncak layar).
    fn ombak_penuh(&self, base_isi: f32) -> Vec<f32> {
        let micro_amp = 0.008 + self.slosh * 0.016;
        (0..COLS)
            .map(|i| {
                let f = i as f32;
                let micro = ((f / 3.4 + self.phase_a).sin() * 0.65
                    + (f / 2.0 + self.phase_b).sin() * 0.35)
                    * micro_amp;
                (base_isi + self.h[i] + micro).clamp(0.0, 1.0)
            })
            .collect()
    }

    pub fn data(&self, gelas: u32) -> WaterData {
        let kurang = self.target.saturating_sub(gelas);
        let isi = self.gerak.isi(self.isi(gelas));
        let berombak = isi > 0.0;
        let sisa = match kurang {
            0 => "Full. Well done".to_string(),
            1 => "1 more cup to go".to_string(),
            n => format!("{n} more cups to go"),
        };
        let target = format!("{:.1}", self.target as f32 * 0.25).replace(".0", "");
        let ombak = if berombak { self.ombak_penuh(isi) } else { vec![0.0; COLS] };
        let tetes = self
            .drops
            .iter()
            .filter(|d| d.life > 0.0)
            .map(|d| WaterTetes { x: d.x, y: d.y })
            .collect();
        WaterData {
            gelas: gelas.to_string(),
            sisa,
            liter: format!("{:.2} of {target} litres", gelas as f32 * 0.25),
            berombak,
            ombak,
            tetes,
            tanda: (1..=self.target)
                .map(|i| WaterTanda { y: 1.0 - i as f32 / self.target as f32 * 0.82, akhir: i == self.target })
                .collect(),
            goal: format!("Goal {}", self.target),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{catat, ringkas_minggu, target, Water, KUNCI_TARGET};
    use std::collections::BTreeMap;

    #[test]
    fn target_dan_catatan_seminggu() {
        let mut kv = BTreeMap::new();
        assert_eq!(target(&kv), 8);
        kv.insert(KUNCI_TARGET.into(), "12".into());
        assert_eq!(target(&kv), 12);
        assert_eq!(catat(&mut kv, 100, 5), 5);
        assert_eq!(catat(&mut kv, 100, 6), 6);
        assert_eq!(catat(&mut kv, 101, 6), 0, "hari baru mulai dari nol");
        catat(&mut kv, 101, 2);
        assert_eq!(ringkas_minggu(&kv), "This week: 6, 2 cups");
        let mut w = Water { target: 12, ..Default::default() };
        let mut n = 0;
        w.pegang(n);
        w.tarik(&mut n, -512.0);
        let d = w.data(n);
        assert_eq!((n, d.tanda.len(), d.goal.as_str()), (12, 12, "Goal 12"));
        assert!(d.ombak.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn tarik_dan_batas() {
        let (mut w, mut n) = (Water::default(), 2);
        w.pegang(n);
        w.tarik(&mut n, -130.0);
        assert_eq!((n, w.data(n).sisa.as_str()), (4, "4 more cups to go"));
        w.tarik(&mut n, -9999.0);
        assert_eq!((n, w.data(n).liter.as_str()), (8, "2.00 of 2 litres"));
        w.ubah(&mut n, 1);
        assert_eq!(n, 8);
    }

    #[test]
    fn gerak_gyro_dan_accel_memiringkan_ombak() {
        let mut w = Water::default();
        for _ in 0..25 {
            w.set_motion_2d(9.81, 0.0, 2.5);
        }
        assert!(w.tilt > 0.8);
        assert!(w.slosh > 0.5);
        let d = w.data(3);
        assert_eq!(d.ombak.len(), 25);
        assert!(d.ombak.iter().all(|v| (0.0..=1.0).contains(v)));
        assert!(d.ombak[24] > d.ombak[0], "miring kanan 90° menaikkan sisi kanan");
    }
}
