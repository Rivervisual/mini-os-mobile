//! Kapan app Android dianggap di layar, apa yang terjadi saat masuk dan keluar,
//! dan pengambilan frame-nya.

use std::time::{Duration, Instant};

use os_ui::canvas::Backbuffer;
use os_ui::mini::{MiniOs, STATUS_H};

use crate::dockdroid;
use crate::gpu_ui::GpuUi;
use crate::perf;
use crate::wl_compositor::EmbeddedCompositor;

/// Apa yang ada di layar; selalu tepat satu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    /// Hanya OS.
    Shell,
    /// App Android di depan.
    App,
    /// App di depan, shell menggambar di atasnya (gestur, sheet, toast, volume).
    AppCovered,
    /// App sedang mengecil menuju Start.
    AppShrinking,
}

impl View {
    pub fn of(os: &MiniOs) -> Self {
        if os.android_shrinking() {
            View::AppShrinking
        } else if os.shell_overlaps_android() {
            View::AppCovered
        } else if os.is_android_app_foreground() {
            View::App
        } else {
            View::Shell
        }
    }
}

/// Yang harus dilakukan pemanggil sesudah `sync`.
#[derive(Default)]
pub struct Sync {
    pub repaint: bool,
    /// Isi framebuffer CPU tidak berlaku lagi.
    pub resync: bool,
}

/// Hasil `take_frames`.
#[derive(Default)]
pub struct Frames {
    /// Android mengirim frame yang belum dibalas.
    pub committed: bool,
    /// Baris `bb` yang ditulis langsung oleh frame app (jalur CPU).
    pub dirty_rows: Option<(usize, usize)>,
    /// Frame app masuk `android_fb`, jadi shell harus digambar ulang di atasnya.
    pub under_shell: bool,
}

pub struct Session {
    nav_y: i32,
    was_fg: bool,
    /// `bb` memuat frame app yang lebih baru dari `android_fb`.
    bb_newer: bool,
    refresh_due: Option<Instant>,
    unboost_at: Option<Instant>,
    /// Shell pernah digambar di atas app dan layar belum dikembalikan ke frame Android.
    pub shell_over_app: bool,
}

impl Session {
    pub fn new(nav_y: i32) -> Self {
        Self { nav_y, was_fg: false, bb_newer: false, refresh_due: None, unboost_at: None, shell_over_app: false }
    }

    /// Selaraskan DockDroid dengan keadaan jendela MiniOs.
    pub fn sync(
        &mut self,
        view: View,
        os: &mut MiniOs,
        compositor: Option<&mut EmbeddedCompositor>,
        bb: &Backbuffer,
        app_plane_on: bool,
    ) -> Sync {
        let mut out = Sync::default();
        let fg = view != View::Shell;
        if fg && !self.was_fg {
            self.unboost_at = None;
            perf::set_foreground_boost(true);
            dockdroid::notify_focus(os.active_android_pkg().unwrap_or("android"));
            out.resync = true;
            out.repaint = true;
        } else if !fg && self.was_fg {
            // Dengan bidang app, `bb` tidak pernah berisi piksel app: ambil potret sekarang.
            if app_plane_on {
                if let Some(comp) = compositor {
                    snapshot(os, comp);
                }
                self.bb_newer = false;
                out.resync = true;
            }
            // Boost dipertahankan sebentar agar animasi tutup app tetap mulus.
            self.unboost_at = Some(Instant::now() + Duration::from_millis(900));
            self.keep_snapshot(os, bb);
            dockdroid::notify_blur(os.active_android_pkg().unwrap_or("android"));
            dockdroid::send_home_key();
            // Tunda refresh daftar APK agar tidak memblokir frame pertama animasi tutup.
            self.refresh_due = Some(Instant::now() + Duration::from_millis(400));
            out.repaint = true;
        }
        self.was_fg = fg;
        if !fg && self.refresh_due.is_some_and(|t| Instant::now() >= t) {
            self.refresh_due = None;
            os.refresh_android_apps();
        }
        if !fg && self.unboost_at.is_some_and(|t| Instant::now() >= t) {
            self.unboost_at = None;
            perf::set_foreground_boost(false);
        }
        // Shell sudah tidak menimpa app: kembalikan layar ke frame Android.
        if self.shell_over_app && view != View::AppCovered {
            self.shell_over_app = false;
            if fg {
                out.repaint = true;
                out.resync = true;
            }
        }
        out
    }

    /// Salin potret app dari `bb` (jalur CPU) ke `android_fb` bila `bb` yang lebih baru.
    pub fn keep_snapshot(&mut self, os: &mut MiniOs, bb: &Backbuffer) {
        if !self.bb_newer || !os.android_fb_valid {
            return;
        }
        let width = bb.width as usize;
        let rows = (os.android_fb.height as usize).min((self.nav_y - STATUS_H).max(0) as usize);
        let from = STATUS_H as usize * width;
        let n = rows * width;
        os.android_fb.pixels[..n].copy_from_slice(&bb.pixels[from..from + n]);
        self.bb_newer = false;
    }

    /// Ambil frame Android yang baru, ke tempat yang sesuai dengan keadaan layar.
    pub fn take_frames(
        &mut self,
        view: View,
        os: &mut MiniOs,
        compositor: Option<&mut EmbeddedCompositor>,
        bb: &mut Backbuffer,
        gpu: &GpuUi,
        repaint: bool,
    ) -> Frames {
        let mut out = Frames::default();
        let Some(comp) = compositor else { return out };
        if !comp.poll() {
            return out;
        }
        out.committed = true;
        let fg = view != View::Shell;
        let covered = view == View::AppCovered;
        // Dengan GPU, app tetap jadi bidang sendiri walau tirai atau gestur ada di atasnya.
        if fg && gpu.ready() && gpu.app_ok() && comp.single_present_frame().is_some() {
            os.android_fb_valid = true;
            os.clear_android_launching();
            self.bb_newer = false;
        } else if fg && !repaint && !covered && !gpu.ready() {
            // Semua disalin ke `bb` dulu, agar `/dev/fb0` tidak terbaca setengah jadi.
            // Selalu salin penuh: damage dari HWC tidak bisa dipercaya (layar pernah diam total).
            let width = bb.width as i32;
            if let Some(rows) = comp.composite_into_dirty(&mut bb.pixels, width, self.nav_y, STATUS_H, true) {
                os.android_fb_valid = true;
                os.clear_android_launching();
                self.bb_newer = true;
                out.dirty_rows = Some(rows);
            }
        } else {
            let (vw, vh) = os.android_viewport();
            if comp.composite_into(&mut os.android_fb.pixels, vw as i32, vh as i32, 0) {
                os.android_fb_valid = true;
                if fg {
                    os.clear_android_launching();
                }
                self.bb_newer = false;
                // Dengan GPU, app yang tidak bisa jadi bidang sendiri digambar ulang oleh GPU.
                out.under_shell = covered || (fg && gpu.ready());
            }
            if !fg {
                // Background/preboot: langsung balas frame.done dan release agar HWC tidak macet.
                comp.finish_frame();
                out.committed = false;
            }
        }
        out
    }
}

/// Potret app untuk kartu Task Manager dan animasi tutup.
pub fn snapshot(os: &mut MiniOs, compositor: &mut EmbeddedCompositor) {
    let (vw, vh) = os.android_viewport();
    os.android_fb_valid |= compositor.composite_into(&mut os.android_fb.pixels, vw as i32, vh as i32, 0);
}

/// Permintaan shell untuk DockDroid; `true` bila layar harus digambar ulang.
pub fn handle_requests(os: &mut MiniOs) -> bool {
    let mut repaint = false;
    if let Some(cap_mb) = os.take_android_ram_cap() {
        dockdroid::set_ram_cap(cap_mb);
    }
    if os.take_android_stop() {
        dockdroid::stop_container();
        os.android_fb_valid = false;
        repaint = true;
    }
    for pkg in os.take_android_stop_pkgs() {
        dockdroid::force_stop_app(pkg);
    }
    if let Some(pct) = os.take_android_render_scale() {
        dockdroid::set_render_scale(pct);
    }
    if let Some(pkg) = os.take_android_launch() {
        if pkg.is_empty() {
            dockdroid::spawn_preboot();
        } else {
            perf::boost_temporarily(4000);
            dockdroid::launch_app(pkg);
        }
    }
    repaint
}
