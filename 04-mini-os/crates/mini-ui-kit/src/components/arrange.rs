//! Pembagian area sederhana: baris, kolom, grid.

use super::Area;

/// `n` kolom sama lebar; sisa piksel pembagian masuk ke kolom terakhir.
pub fn row(a: Area, n: usize, gap: i32) -> Vec<Area> {
    let n = n.max(1) as i32;
    let w = (a.2 - gap * (n - 1)) / n;
    (0..n).map(|i| (a.0 + i * (w + gap), a.1, if i == n - 1 { a.2 - i * (w + gap) } else { w }, a.3)).collect()
}

/// `n` baris setinggi `item_h` yang ditumpuk dari `(x, y)`.
pub fn column(x: i32, y: i32, w: i32, item_h: i32, n: usize, gap: i32) -> Vec<Area> {
    (0..n as i32).map(|i| (x, y + i * (item_h + gap), w, item_h)).collect()
}

/// Grid `cols` kolom untuk `n` item setinggi `item_h`.
pub fn grid(x: i32, y: i32, w: i32, cols: usize, item_h: i32, n: usize, gap: i32) -> Vec<Area> {
    let cols = cols.max(1);
    let cells = row((x, y, w, item_h), cols, gap);
    (0..n)
        .map(|i| {
            let c = cells[i % cols];
            (c.0, y + (i / cols) as i32 * (item_h + gap), c.2, item_h)
        })
        .collect()
}
