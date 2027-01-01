//! Kirim `[panjang u32][flags u32]`, lalu bila ada `REQ_APP` sebelas u32 bidang app
//! (offset, stride, rgba, sumber x y w h, tujuan x y w h; fd-nya lewat SCM_RIGHTS), lalu
//! daftar gambar. Panel sendiri yang menskalakan sumber ke tujuan.
//! Panjang 0 = pakai gambar UI terakhir; panjang 0 tanpa app = lepaskan layar.
//! Dengan `REQ_SEQUENCE` isinya deretan `[panjang u32][daftar gambar]`; compositor boleh
//! berhenti menampilkan, tetapi tetap menerapkan tekstur dan lapisan semua frame.
//! Saat siap compositor mengirim `READY` lalu nomor versi; tiap permintaan dijawab satu byte.

pub const VERSION: u8 = 8;

pub const REQ_APP: u32 = 1;
pub const REQ_SEQUENCE: u32 = 2;
/// Buffer app sama dengan frame sebelumnya: compositor boleh menjawab sebelum panel selesai.
pub const REQ_APP_SAME: u32 = 4;
/// Permintaan membawa `native_handle_t` asli (semua fd via SCM_RIGHTS + ints) untuk import GPU.
pub const REQ_APP_HANDLE: u32 = 8;

pub const REPLY_READY: u8 = b'R';
pub const REPLY_SHOWN: u8 = b'K';
pub const REPLY_REJECTED: u8 = b'E';

#[cfg(test)]
mod tests {
    use crate::*;

    /// Header C harus sama persis dengan konstanta di sini.
    #[test]
    fn c_header_matches() {
        let h = include_str!("../../../compositor/protocol.h");
        let want = [
            ("GFX_VERSION", u32::from(super::VERSION)),
            ("OP_GRAD", OP_GRAD.into()),
            ("OP_RRECT", OP_RRECT.into()),
            ("OP_TEXDEF", OP_TEXDEF.into()),
            ("OP_MASK", OP_MASK.into()),
            ("OP_RING", OP_RING.into()),
            ("OP_IMGDEF", OP_IMGDEF.into()),
            ("OP_TARGET", OP_TARGET.into()),
            ("OP_END", OP_END.into()),
            ("OP_QUAD", OP_QUAD.into()),
            ("OP_HOLE", OP_HOLE.into()),
            ("OP_CLIP", OP_CLIP.into()),
            ("OP_BOX", OP_BOX.into()),
            ("OP_SHADOW", OP_SHADOW.into()),
            ("REQ_APP", super::REQ_APP),
            ("REQ_SEQUENCE", super::REQ_SEQUENCE),
            ("REQ_APP_SAME", super::REQ_APP_SAME),
            ("REQ_APP_HANDLE", super::REQ_APP_HANDLE),
            ("REPLY_READY", super::REPLY_READY.into()),
            ("REPLY_SHOWN", super::REPLY_SHOWN.into()),
            ("REPLY_REJECTED", super::REPLY_REJECTED.into()),
        ];
        for (name, value) in want {
            let text = h
                .lines()
                .find_map(|l| l.strip_prefix(&format!("#define {name} ")))
                .unwrap_or_else(|| panic!("{name} tidak ada di protocol.h"))
                .trim();
            let got = match text.strip_prefix('\'') {
                Some(c) => u32::from(c.as_bytes()[0]),
                None => text.parse().unwrap(),
            };
            assert_eq!(got, value, "{name}");
        }
    }
}
