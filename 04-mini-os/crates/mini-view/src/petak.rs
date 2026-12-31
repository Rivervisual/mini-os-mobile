//! Petak (treemap) seperti `blocks()` di mockup: luas sebanding dengan nilai.

/// Kotak [x, y, w, h] tiap nilai (urut masukan) di bidang `w` x `h`, sebagai pecahan 0..1.
/// Nilai kecil dibesarkan sedikit (`min` dari jumlah) supaya tetap bisa disentuh.
pub fn petak(nilai: &[f32], w: f32, h: f32, min: f32) -> Vec<[f32; 4]> {
    let jumlah: f32 = nilai.iter().sum();
    let mut urut: Vec<(usize, f32)> = nilai.iter().enumerate().map(|(i, &s)| (i, s.max(jumlah * min).max(1.0))).collect();
    urut.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut hasil = vec![[0.0; 4]; nilai.len()];
    belah(&urut, [0.0, 0.0, w, h], &mut hasil);
    hasil.iter().map(|k| [k[0] / w, k[1] / h, k[2] / w, k[3] / h]).collect()
}

fn belah(a: &[(usize, f32)], [x, y, w, h]: [f32; 4], out: &mut [[f32; 4]]) {
    if a.len() < 2 {
        if let Some(&(i, _)) = a.first() {
            out[i] = [x, y, w, h];
        }
        return;
    }
    let total: f32 = a.iter().map(|o| o.1).sum();
    let (mut i, mut s) = (0, 0.0);
    loop {
        s += a[i].1;
        i += 1;
        if !(i < a.len() - 1 && s + a[i].1 / 2.0 < total / 2.0) {
            break;
        }
    }
    let r = s / total;
    if w > h {
        belah(&a[..i], [x, y, w * r, h], out);
        belah(&a[i..], [x + w * r, y, w - w * r, h], out);
    } else {
        belah(&a[..i], [x, y, w, h * r], out);
        belah(&a[i..], [x, y + h * r, w, h - h * r], out);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn luas_sebanding_dan_menutup_bidang() {
        let k = super::petak(&[10.0, 30.0, 60.0], 200.0, 100.0, 0.0);
        let luas: Vec<f32> = k.iter().map(|k| k[2] * k[3]).collect();
        assert!((luas[0] - 0.1).abs() < 1e-5 && (luas[2] - 0.6).abs() < 1e-5, "{luas:?}");
        assert!((luas.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }
}
