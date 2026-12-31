//! Potret lembar izin untuk uji banding; gambarnya lewat `mini/lembar.rs`.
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
        os.open_modal(crate::mini::modal::ModalKind::Permission {
            title: "Let Recorder use the microphone?".into(),
            message: "It can hear you only while the choice below allows it.".into(),
        });
    }
}
