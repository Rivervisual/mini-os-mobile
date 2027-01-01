//! Jalur normal: daftar gambar dikirim ke compositor GPU, app Android jadi bidang sendiri.

use std::time::Instant;

use os_ui::canvas::Backbuffer;
use os_ui::mini::{MiniOs, NAV_H, STATUS_H};

use super::Turn;
use crate::android::{snapshot, Session, View};
use crate::gpu_ui::{self, GpuUi};
use crate::wl_compositor::EmbeddedCompositor;

pub struct GpuPath {
    client: GpuUi,
    list: mini_gfx::DrawList,
    /// Animasi yang sedang diputar program GPU sendiri.
    playing: bool,
}

impl GpuPath {
    pub fn new(device: os_hal::device::Device, canvas: (u32, u32)) -> Self {
        Self { client: GpuUi::new(device, canvas), list: Default::default(), playing: false }
    }

    /// `true` bila layar harus digambar ulang (server GPU baru hidup atau mati).
    pub fn poll(&mut self) -> bool {
        self.client.poll()
    }

    pub fn client(&self) -> &GpuUi {
        &self.client
    }

    pub fn app_active(&self) -> bool {
        self.client.app_active()
    }

    pub fn label(&self) -> String {
        if self.client.ready() && self.client.frames > 0 {
            format!("GPU · {} frame", self.client.frames)
        } else {
            "CPU (darurat)".into()
        }
    }

    /// `false` bila GPU tidak hidup: jalur CPU yang harus menampilkan putaran ini.
    pub(super) fn present(
        &mut self,
        turn: &Turn,
        os: &mut MiniOs,
        bb: &mut Backbuffer,
        mut compositor: Option<&mut EmbeddedCompositor>,
        session: &mut Session,
    ) -> bool {
        if !self.client.ready() {
            return false;
        }
        let android_fg = turn.view != View::Shell;
        let app = compositor
            .as_deref()
            .filter(|_| android_fg && self.client.app_ok())
            .and_then(|c| c.single_present_frame());
        // Selagi GPU memutar animasi, OS tidak perlu mengirim apa pun kecuali disentuh.
        self.playing &= os.animating_ahead() && !turn.touched && app.is_none();
        let redraw = !self.playing && (turn.dirty || app.is_some() != self.client.app_active());
        os.app_plane = app.is_some();
        // Animasi tutup/Task View memakai potret app: tunda pembacaan CPU snapshot()
        // selama jari masih aktif menyeret agar gesture swipe-up tidak membeku 82 ms di ION uncached.
        if turn.covered && !session.shell_over_app && app.is_some() && !turn.touched {
            if let Some(comp) = compositor.as_deref_mut() {
                snapshot(os, comp);
            }
            session.shell_over_app = true;
        }

        if redraw && os.animating_ahead() && !turn.touched && app.is_none() && !android_fg {
            if let Some(frames) = self.build_ahead(os, bb) {
                self.playing = self.client.play(frames);
                return self.client.ready();
            }
        }
        if redraw || (app.is_some() && turn.app.committed) {
            let building = Instant::now();
            let frame = if redraw { self.build(os, bb) } else { Vec::new() };
            let build_dur = building.elapsed();
            let frame_len = frame.len();
            self.client.note_build(build_dur, frame_len);
            let has_app = app.is_some();
            let placed = app.map(|f| {
                let full = [0, 0, f.width as i32, f.height as i32];
                let vp_h = (bb.height as i32 - STATUS_H - NAV_H).max(1);
                let shown = match os.app_rect {
                    Some([src, dst]) => {
                        let log_w = (bb.width as i32).max(1);
                        let phys_src = [
                            ((src[0] as i64 * f.width as i64) / log_w as i64) as i32,
                            ((src[1] as i64 * f.height as i64) / vp_h as i64) as i32,
                            ((src[2] as i64 * f.width as i64) / log_w as i64).max(1) as i32,
                            ((src[3] as i64 * f.height as i64) / vp_h as i64).max(1) as i32,
                        ];
                        [phys_src, dst]
                    }
                    None => [full, [0, STATUS_H, bb.width as i32, vp_h]],
                };
                (f, shown)
            });
            let t_pres = Instant::now();
            let ok = self.client.present(frame, placed, !turn.app.committed);
            let pres_dur = t_pres.elapsed();
            if build_dur.as_millis() >= 16 || pres_dur.as_millis() >= 40 {
                gpu_ui::log(&format!(
                    "SPIKE screen={} build={}us pres={}us sz={} redraw={} app={}",
                    os.debug_screen_name(),
                    build_dur.as_micros(),
                    pres_dur.as_micros(),
                    frame_len,
                    redraw,
                    has_app
                ));
            }
            if ok && turn.app.committed {
                if let Some(comp) = compositor {
                    comp.finish_frame();
                }
            }
        }
        self.client.ready()
    }

    fn build(&mut self, os: &mut MiniOs, bb: &mut Backbuffer) -> Vec<u8> {
        self.list.clear();
        bb.list = Some(std::mem::take(&mut self.list));
        os.render(bb);
        self.list = bb.list.take().unwrap_or_default();
        self.list.frame()
    }

    /// Seluruh deretan frame animasi sekaligus, untuk diputar program GPU.
    fn build_ahead(&mut self, os: &mut MiniOs, bb: &mut Backbuffer) -> Option<Vec<u8>> {
        bb.list = Some(std::mem::take(&mut self.list));
        let building = Instant::now();
        let frames = os.render_ahead(bb);
        if let Some(f) = &frames {
            gpu_ui::log(&format!("ANIMASI cpu: susun {} ms, {} KB", building.elapsed().as_millis(), f.len() / 1024));
        }
        self.list = bb.list.take().unwrap_or_default();
        frames
    }
}
