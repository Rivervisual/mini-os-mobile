//! Value scanner ringan (read-only) untuk debugging state memori aplikasi/game lokal.

#[derive(Debug, Clone, PartialEq)]
pub enum ValueType {
    I32(i32),
    I64(i64),
    F32(f32),
    Bytes(Vec<u8>),
}

impl ValueType {
    pub fn to_ne_bytes(&self) -> Vec<u8> {
        match self {
            ValueType::I32(v) => v.to_ne_bytes().to_vec(),
            ValueType::I64(v) => v.to_ne_bytes().to_vec(),
            ValueType::F32(v) => v.to_ne_bytes().to_vec(),
            ValueType::Bytes(b) => b.clone(),
        }
    }

    pub fn alignment(&self) -> usize {
        match self {
            ValueType::I32(_) | ValueType::F32(_) => 4,
            ValueType::I64(_) => 8,
            ValueType::Bytes(_) => 1,
        }
    }
}

/// Scan satu chunk buffer memori dan kembalikan daftar alamat absolut yang cocok.
pub fn scan_chunk(base_addr: u64, data: &[u8], target: &ValueType, max_hits: usize) -> Vec<u64> {
    let needle = target.to_ne_bytes();
    if needle.is_empty() || data.len() < needle.len() || max_hits == 0 {
        return Vec::new();
    }
    let step = target.alignment();
    let mut hits = Vec::new();
    let limit = data.len() - needle.len();
    let mut off = 0usize;
    while off <= limit {
        if &data[off..off + needle.len()] == needle.as_slice() {
            hits.push(base_addr + off as u64);
            if hits.len() >= max_hits {
                break;
            }
        }
        off += step;
    }
    hits
}

/// Filter ulang daftar kandidat alamat menggunakan closure pembaca memori (mis. `read_process_mem`).
pub fn narrow_scan<F>(candidates: &[u64], target: &ValueType, mut read_at: F) -> Vec<u64>
where
    F: FnMut(u64, usize) -> Option<Vec<u8>>,
{
    let needle = target.to_ne_bytes();
    let mut out = Vec::new();
    for &addr in candidates {
        if let Some(bytes) = read_at(addr, needle.len()) {
            if bytes.as_slice() == needle.as_slice() {
                out.push(addr);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scans_i32_aligned_and_narrows() {
        let mut mem = vec![0u8; 32];
        mem[4..8].copy_from_slice(&1000i32.to_ne_bytes());
        mem[16..20].copy_from_slice(&1000i32.to_ne_bytes());

        let hits = scan_chunk(0x1000, &mem, &ValueType::I32(1000), 10);
        assert_eq!(hits, vec![0x1004, 0x1010]);

        // Simulasikan hanya alamat kedua yang berubah menjadi 1250
        mem[16..20].copy_from_slice(&1250i32.to_ne_bytes());
        let narrowed = narrow_scan(&hits, &ValueType::I32(1250), |addr, len| {
            let off = (addr - 0x1000) as usize;
            mem.get(off..off + len).map(|s| s.to_vec())
        });
        assert_eq!(narrowed, vec![0x1010]);
    }

    #[test]
    fn scans_bytes_unaligned() {
        let mem = b"xxGOLD123yy";
        let hits = scan_chunk(0x2000, mem, &ValueType::Bytes(b"GOLD".to_vec()), 10);
        assert_eq!(hits, vec![0x2002]);
    }
}
