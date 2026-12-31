//! Potret lembar bagikan untuk uji banding; gambarnya lewat `mini/lembar.rs`.
use super::Jembatan;
use crate::canvas::Backbuffer;
use crate::mini::MiniOs;

pub(super) struct L;

impl Jembatan for L {
    fn aktif(&self, _os: &MiniOs) -> bool {
        false
    }
    fn gambar(&self, _os: &mut MiniOs, _bb: &mut Backbuffer) {}
    #[cfg(test)]
    fn potret(&self, os: &mut MiniOs, _keadaan: &str) {
        use crate::mini::state::MiniAction;
        use mini_ui_kit::MiniIcon as I;
        let items = [(I::Messages, "Messages", 7), (I::Globe, "Brave", 4), (I::Bluetooth, "Bluetooth", 2), (I::Files, "Files", 1), (I::Copy, "Copy", 0)];
        for (_, nama, kali) in items {
            let kali = if kali == 0 { "0.6".to_string() } else { kali.to_string() };
            os.prefs.kv.insert(format!("share.{nama}"), kali);
        }
        os.open_modal(crate::mini::modal::ModalKind::Share {
            title: "Share photo".into(),
            items: items.map(|(i, n, _)| crate::mini::modal::pilihan(i, n, MiniAction::ModalClose)).into(),
        });
    }
}
