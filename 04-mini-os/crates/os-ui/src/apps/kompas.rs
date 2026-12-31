//! Compass: pita derajat, 3 px CSS tiap derajat. Tidak menggambar.
use super::layar::{KompasData, KompasGaris, KompasHuruf};

const ARAH: [&str; 8] = ["North", "North-east", "East", "South-east", "South", "South-west", "West", "North-west"];
const SINGKAT: [&str; 8] = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"];

/// `lebar` = lebar layar, px CSS.
pub fn data(hadap: f32, lebar: f32) -> KompasData {
    let h = (hadap.round() as i32).rem_euclid(360);
    let (mut garis, mut huruf) = (Vec::new(), Vec::new());
    let n = (lebar / 30.0).ceil() as i32;
    let tengah = (h as f32 / 5.0).round() as i32 * 5;
    for d in (-n..=n).map(|k| tengah + k * 5) {
        let v = d.rem_euclid(360);
        let x = lebar / 2.0 + (d - h) as f32 * 3.0;
        let utama = v % 45 == 0;
        garis.push(KompasGaris { x: (x - 2.0) / lebar, h: if utama { 70.0 } else if v % 15 == 0 { 44.0 } else { 24.0 }, utama });
        if utama {
            huruf.push(KompasHuruf { x: (x - 20.0) / lebar, t: SINGKAT[v as usize / 45].into() });
        }
    }
    KompasData { derajat: format!("{h}°"), arah: ARAH[(h as f32 / 45.0).round() as usize % 8].into(), garis, huruf }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn arah_mengikuti_derajat() {
        let d = data(-66.0, 360.0);
        assert_eq!((d.derajat.as_str(), d.arah.as_str()), ("294°", "North-west"));
        assert_eq!(data(359.6, 360.0).arah, "North");
        let u = data(0.0, 360.0);
        assert!(u.garis.iter().any(|g| g.utama && (g.x * 360.0 - 178.0).abs() < 0.01), "utara tepat di tengah");
    }
}
