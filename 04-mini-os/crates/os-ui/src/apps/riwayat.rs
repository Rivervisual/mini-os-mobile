//! Riwayat panggilan, tersimpan di kv `phone.riwayat`: `jenis|menit|waktu|nomor` per baris, terbaru di depan.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jenis {
    Masuk,
    Keluar,
    TakTerjawab,
    Ditolak,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panggilan {
    pub nomor: String,
    pub jenis: Jenis,
    pub menit: u32,
    /// Detik sejak 1970 (UTC).
    pub waktu: u64,
}

const MAKS: usize = 40;

pub fn baca(kv: Option<&String>) -> Vec<Panggilan> {
    let urai = |b: &str| {
        let mut p = b.splitn(4, '|');
        let jenis = match p.next()? {
            "m" => Jenis::Masuk,
            "k" => Jenis::Keluar,
            "t" => Jenis::TakTerjawab,
            "d" => Jenis::Ditolak,
            _ => return None,
        };
        Some(Panggilan { jenis, menit: p.next()?.parse().ok()?, waktu: p.next()?.parse().ok()?, nomor: p.next()?.to_string() })
    };
    kv.map_or(Vec::new(), |s| s.lines().filter_map(urai).collect())
}

pub fn tulis(daftar: &[Panggilan]) -> String {
    let baris = |p: &Panggilan| {
        let j = match p.jenis {
            Jenis::Masuk => 'm',
            Jenis::Keluar => 'k',
            Jenis::TakTerjawab => 't',
            Jenis::Ditolak => 'd',
        };
        format!("{j}|{}|{}|{}", p.menit, p.waktu, p.nomor)
    };
    daftar.iter().take(MAKS).map(baris).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn riwayat_bolak_balik() {
        let r = vec![
            Panggilan { nomor: "555 0101".into(), jenis: Jenis::Keluar, menit: 3, waktu: 100 },
            Panggilan { nomor: "+62|1".into(), jenis: Jenis::Ditolak, menit: 0, waktu: 90 },
        ];
        assert_eq!(baca(Some(&tulis(&r))), r);
        assert!(baca(Some(&"rusak".into())).is_empty());
    }
}
