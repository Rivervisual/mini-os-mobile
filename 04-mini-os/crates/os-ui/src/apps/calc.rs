//! Logika Calculator, ditiru dari `calc()` di design-preview/kadar.src.html. Tidak menggambar.
use super::layar::{CalculatorBagian, CalculatorData};

const TOMBOL: [char; 18] = ['C', '⌫', '÷', '7', '8', '9', '×', '4', '5', '6', '-', '1', '2', '3', '+', '0', '.', '='];
const OPERATOR: [char; 4] = ['+', '-', '×', '÷'];

#[derive(Default)]
pub struct Calc {
    ketikan: String,
    pita: Vec<(String, String)>,
}

/// Hitung dengan urutan operasi; `None` bila belum ada angka yang bisa dihitung.
pub fn hitung(e: &str) -> Option<String> {
    let mut token = Vec::new();
    let mut angka = String::new();
    for c in e.chars() {
        if c.is_ascii_digit() || c == '.' {
            angka.push(c);
        } else {
            if !angka.is_empty() {
                token.push(std::mem::take(&mut angka));
            }
            token.push(c.to_string());
        }
    }
    if !angka.is_empty() {
        token.push(angka);
    }
    let mut i = 0;
    fn nilai(t: &[String], i: &mut usize) -> Option<f64> {
        let mut tanda = 1.0;
        while t.get(*i).is_some_and(|x| x == "-") {
            tanda = -tanda;
            *i += 1;
        }
        let x = t.get(*i)?.parse::<f64>().ok()?;
        *i += 1;
        Some(tanda * x)
    }
    fn suku(t: &[String], i: &mut usize) -> Option<f64> {
        let mut v = nilai(t, i)?;
        while let Some(op) = t.get(*i).filter(|x| *x == "×" || *x == "÷") {
            *i += 1;
            let b = nilai(t, i)?;
            v = if op == "×" { v * b } else { v / b };
        }
        Some(v)
    }
    let mut v = suku(&token, &mut i)?;
    while let Some(op) = token.get(i).filter(|x| *x == "+" || *x == "-") {
        i += 1;
        let b = suku(&token, &mut i)?;
        v = if op == "+" { v + b } else { v - b };
    }
    if !v.is_finite() {
        return None;
    }
    let s = format!("{v:.8}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    Some(if s == "-0" { "0".into() } else { s.into() })
}

fn tanpa_operator_akhir(s: &str) -> &str {
    s.strip_suffix(OPERATOR).unwrap_or(s)
}

impl Calc {
    pub fn tombol(&mut self, i: u32) {
        let Some(&k) = TOMBOL.get(i as usize) else { return };
        match k {
            'C' => self.ketikan.clear(),
            '⌫' => {
                self.ketikan.pop();
            }
            '=' => {
                let soal = tanpa_operator_akhir(&self.ketikan).to_string();
                if let Some(r) = hitung(&soal) {
                    self.pita.push((soal, r.clone()));
                    self.ketikan = r;
                }
            }
            op if OPERATOR.contains(&op) => {
                let ada = !self.ketikan.is_empty();
                self.ketikan = tanpa_operator_akhir(&self.ketikan).to_string();
                if ada {
                    self.ketikan.push(op);
                }
            }
            c => {
                let sudah_koma = self.ketikan.rsplit(|x: char| !x.is_ascii_digit() && x != '.').next().is_some_and(|a| a.contains('.'));
                if (c != '.' || !sudah_koma) && self.ketikan.len() < 24 {
                    self.ketikan.push(c);
                }
            }
        }
    }

    #[cfg(any(test, feature = "contoh"))]
    pub fn ketik(&mut self, k: char) {
        if let Some(i) = TOMBOL.iter().position(|&x| x == k) {
            self.tombol(i as u32);
        }
    }

    /// Pakai lagi hasil dari pita: 0 = yang lebih lama dari dua yang tampil.
    pub fn pakai(&mut self, i: u32) {
        let mulai = self.pita.len().saturating_sub(2);
        if let Some((_, r)) = self.pita.get(mulai + i as usize) {
            self.ketikan = r.clone();
        }
    }

    /// Hitungan terakhir di pita, untuk tile Start.
    pub fn terakhir(&self) -> Option<(String, String)> {
        self.pita.last().map(|(s, r)| (s.replace('-', "−"), r.replace('-', "−")))
    }

    pub fn data(&self) -> CalculatorData {
        let soal = tanpa_operator_akhir(&self.ketikan);
        let jawab = hitung(soal).unwrap_or_else(|| if soal.chars().any(|c| c.is_ascii_digit()) { "Error".into() } else { "0".into() });
        let minus = |s: &str| s.replace('-', "−");
        let mut bagian = Vec::new();
        let mut angka = String::new();
        for c in self.ketikan.chars() {
            if OPERATOR.contains(&c) {
                bagian.push(CalculatorBagian { angka: std::mem::take(&mut angka), op: format!(" {} ", minus(&c.to_string())) });
            } else {
                angka.push(c);
            }
        }
        if !angka.is_empty() {
            bagian.push(CalculatorBagian { angka, op: String::new() });
        }
        let tampil = &self.pita[self.pita.len().saturating_sub(2)..];
        let baris = |i: usize| tampil.get(i).map_or((String::new(), String::new()), |(s, r)| (format!("{} = ", minus(s)), minus(r)));
        let ((lama0, hasil0), (lama1, hasil1)) = (baris(0), baris(1));
        let n = jawab.len();
        CalculatorData {
            ada0: !tampil.is_empty(),
            lama0,
            hasil0,
            ada1: tampil.len() > 1,
            lama1,
            hasil1,
            bagian,
            besar: n <= 6,
            sedang: n > 6 && n <= 9,
            kecil: n > 9,
            jawab: minus(&jawab),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Calc;

    fn ketik(c: &mut Calc, s: &str) {
        for k in s.chars() {
            c.ketik(k);
        }
    }

    #[test]
    fn urutan_operasi_dan_pita() {
        let mut c = Calc::default();
        ketik(&mut c, "2+3×4");
        assert_eq!(c.data().jawab, "14");
        ketik(&mut c, "=");
        assert_eq!((c.data().lama0.as_str(), c.data().hasil0.as_str()), ("2+3×4 = ", "14"));
        ketik(&mut c, "C0.1+0..2=");
        assert_eq!(c.data().jawab, "0.3");
        ketik(&mut c, "C5÷0");
        assert_eq!(c.data().jawab, "Error");
        c.pakai(0);
        assert_eq!(c.data().jawab, "14");
    }
}
