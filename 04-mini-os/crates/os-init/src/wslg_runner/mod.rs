//! Pure-Rust WSLg Wayland Client Runner untuk Mini OS (`os-ui` + `EmbeddedCompositor` + `DockDroid`).
//!
//! Membuka 1 jendela native di WSLg (`/mnt/wslg/runtime-dir/wayland-0`) TANPA QEMU,
//! menjalankan `EmbeddedCompositor` di `/run/user/0/wayland-1` untuk Android `DockDroid`,
//! dan menyatukan Status Bar + Home + Nav Bar + app Android dalam 1 OS utuh.

mod client;
mod events;
mod shm;
mod wire;

use std::os::raw::c_int;
use std::os::unix::io::{AsRawFd, RawFd};
use std::time::{Duration, Instant};

use os_ui::canvas::Backbuffer;
use os_ui::mini::MiniOs;
use os_ui::{PointerEvent as UiPointerEvent, SystemAction};

use crate::dockdroid;
use crate::perf;
use crate::wl_compositor::EmbeddedCompositor;

use self::client::{HostInput, WslgClient};
use self::shm::ShmFrame;
use self::wire::{poll, PollFd, DEFAULT_OS_H, DEFAULT_OS_W, NAV_H, POLLIN, STATUS_H};

fn parse_res_str(s: &str) -> Option<(i32, i32)> {
    let (ws, hs) = s.trim().split_once('x').or_else(|| s.trim().split_once('X'))?;
    let w = ws.trim().parse::<i32>().ok()?;
    let h = hs.trim().parse::<i32>().ok()?;
    if w >= 320 && h >= 480 && w <= 4096 && h <= 4096 {
        Some((w, h))
    } else {
        None
    }
}

fn resolve_os_size() -> (i32, i32) {
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--res" {
            if let Some(val) = args.next().and_then(|v| parse_res_str(&v)) {
                return val;
            }
        } else if let Some(val) = a.strip_prefix("--res=").and_then(parse_res_str) {
            return val;
        }
    }
    if let Ok(env) = std::env::var("OS_RES") {
        if let Some(val) = parse_res_str(&env) {
            return val;
        }
    }
    if std::path::Path::new(os_hal::device::PATH).exists() {
        let dev = os_hal::device::Device::get();
        if dev.ui_width >= 320 {
            let w = dev.ui_width as i32;
            let h = (w * 16 / 9).max(480);
            return (w, h);
        }
    }
    (DEFAULT_OS_W, DEFAULT_OS_H)
}

pub fn run_wslg() -> Result<(), String> {
    let (os_w, os_h) = resolve_os_size();
    let runtime = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/mnt/wslg/runtime-dir".into());
    let disp = std::env::var("WAYLAND_DISPLAY").unwrap_or_else(|_| "wayland-0".into());
    let sock = format!("{runtime}/{disp}");
    println!("[wslg] Menghubungkan Mini OS ke WSLg: {}", sock);

    let mut host = WslgClient::connect(&sock, os_w, os_h)?;
    let mut shm: Option<ShmFrame> = None;
    host.create_window(&mut shm)?;
    println!("[wslg] Jendela OS native {}x{} aktif (tanpa QEMU!).", os_w, os_h);

    let _ = std::fs::create_dir_all("/run/user/0/pulse");
    let _ = std::fs::OpenOptions::new().create(true).write(true).open("/run/user/0/pulse/native");
    let vp_h = (os_h - STATUS_H - NAV_H) as u32;
    let mut compositor = EmbeddedCompositor::bind("/run/user/0/wayland-1", os_w as u32, vp_h)?;
    let seat = compositor.seat();
    println!("[wslg] Embedded Wayland Compositor aktif di /run/user/0/wayland-1 ({}x{}).", os_w, vp_h);

    dockdroid::set_keep_warm(true);
    dockdroid::init_ctl_server();
    dockdroid::spawn_preboot();

    let mut bb = Backbuffer::new(os_w as u32, os_h as u32);
    let mut os = MiniOs::new(os_w, os_h, "WSL2 NATIVE");
    let mut host_events: Vec<HostInput> = Vec::with_capacity(64);
    let mut wl_fds: Vec<(RawFd, i16)> = Vec::with_capacity(8);
    let mut pfds: Vec<PollFd> = Vec::with_capacity(16);
    let nav_y = os_h - NAV_H;
    let gesture_zone_y = nav_y - 16;
    let mut android_was_fg = false;
    let mut android_fb_stale = false;
    let mut touch_to_android = false;
    let mut pending_present = false;

    os.render(&mut bb);
    if let Some(s) = shm.as_mut() {
        if let Some(bid) = s.write_frame_scaled(&bb.pixels, os_w, os_h, host.hover_btn, host.maximized) {
            host.present(bid);
        } else {
            pending_present = true;
        }
    }

    let mut shell_over_android = false;
    while host.alive {
        let frame_start = Instant::now();
        let mut force_repaint = false;
        let mut wl_committed = false;
        let mut android_updated = false;
        dockdroid::poll_ctl();
        for (pkg, title, body) in dockdroid::take_notifications() {
            os.push_android_notification(&pkg, &title, &body);
            force_repaint = true;
        }
        if let Some(show) = dockdroid::take_ime_state() {
            os.set_android_ime(show);
            force_repaint = true;
        }
        os.dockdroid_ready = dockdroid::is_ready();

        if dockdroid::take_clear_loading() {
            os.clear_android_launching();
            force_repaint = true;
        }

        // 1. Terima & kirim input WSLg native SEGERA ke Android/MiniOs (input-first!).
        host_events.clear();
        host.recv_and_dispatch(&mut shm, &mut host_events);
        if let Some((nw, nh)) = host.pending_resize.take() {
            if host.alloc_shm(&mut shm, nw, nh).is_ok() {
                force_repaint = true;
            }
        }
        let android_fg_in = os.android_gets_input();
        for ev in host_events.drain(..) {
            match ev {
                HostInput::Quit => {
                    host.alive = false;
                    break;
                }
                HostInput::Down { x, y } if android_fg_in && y >= STATUS_H && y < gesture_zone_y => {
                    touch_to_android = true;
                    seat.send_touch_down(x, y - STATUS_H);
                }
                HostInput::Move { x, y } if android_fg_in && touch_to_android => {
                    seat.send_touch_motion(x, (y - STATUS_H).clamp(0, nav_y - STATUS_H - 1));
                }
                HostInput::Move { x, y } if android_fg_in && y >= STATUS_H && y < gesture_zone_y && !os.gesture_active() => {
                    seat.send_pointer_hover(x, y - STATUS_H);
                }
                HostInput::Up { .. } if android_fg_in && touch_to_android => {
                    touch_to_android = false;
                    seat.send_touch_up();
                }
                HostInput::Scroll { value120, discrete } if android_fg_in => {
                    seat.send_scroll(value120, discrete);
                }
                HostInput::Key { code, pressed } if android_fg_in => {
                    seat.send_key(code, pressed);
                }
                HostInput::Home => {
                    os.handle_event(UiPointerEvent::Down { x: os_w / 2, y: nav_y + 30 });
                    os.handle_event(UiPointerEvent::Up { x: os_w / 2, y: nav_y + 30 });
                }
                HostInput::Down { x, y } => { os.handle_event(UiPointerEvent::Down { x, y }); }
                HostInput::Move { x, y } => { os.handle_event(UiPointerEvent::Move { x, y }); }
                HostInput::Up { x, y } => { os.handle_event(UiPointerEvent::Up { x, y }); }
                _ => {}
            }
        }
        for ev in os.take_android_ime_events() {
            match ev {
                os_ui::mini::AndroidImeEvent::Char(c) => { let _ = seat.send_ascii_char(c); }
                os_ui::mini::AndroidImeEvent::Backspace => {
                    seat.send_key(14, true);
                    seat.send_key(14, false);
                }
                os_ui::mini::AndroidImeEvent::Enter => {
                    seat.send_key(28, true);
                    seat.send_key(28, false);
                }
            }
        }
        seat.flush();

        // 2. Sinkronisasi focus/blur auto-freeze DockDroid.
        let android_fg = os.is_android_app_foreground();
        if android_fg && !android_was_fg {
            dockdroid::notify_focus(os.active_android_pkg().unwrap_or("android"));
            force_repaint = true;
        } else if !android_fg && android_was_fg {
            if android_fb_stale && os.android_fb_valid {
                let w_us = os_w as usize;
                let h_copy = (os.android_fb.height as usize).min((nav_y - STATUS_H).max(0) as usize);
                let src_off = (STATUS_H as usize) * w_us;
                let n_px = h_copy * w_us;
                os.android_fb.pixels[..n_px].copy_from_slice(&bb.pixels[src_off..src_off + n_px]);
                android_fb_stale = false;
            }
            dockdroid::notify_blur(os.active_android_pkg().unwrap_or("android"));
            touch_to_android = false;
            os.refresh_android_apps();
            force_repaint = true;
        }
        android_was_fg = android_fg;
        let overlap = os.shell_overlaps_android();
        if shell_over_android && !overlap {
            shell_over_android = false;
            force_repaint |= android_fg;
        }
        let mut frame_under_shell = false;

        // 3. Terima frame terbaru dari Android HWC -> komposit ke Backbuffer `bb`.
        if compositor.poll() {
            wl_committed = true;
            if android_fg && !force_repaint && !overlap {
                if compositor.composite_into_dirty(&mut bb.pixels, os_w, nav_y, STATUS_H, !os.android_fb_valid).is_some() {
                    os.android_fb_valid = true;
                    android_fb_stale = true;
                    android_updated = true;
                }
            } else {
                let (vw, vh) = os.android_viewport();
                if compositor.composite_into(&mut os.android_fb.pixels, vw as i32, vh as i32, 0) {
                    os.android_fb_valid = true;
                    android_fb_stale = false;
                    frame_under_shell = overlap;
                }
                if !android_fg {
                    compositor.finish_frame();
                    wl_committed = false;
                }
            }
        }

        match os.take_system_action() {
            SystemAction::Reboot | SystemAction::Poweroff => break,
            SystemAction::None => {}
        }
        if let Some(cap_mb) = os.take_android_ram_cap() {
            dockdroid::set_ram_cap(cap_mb);
        }
        if os.take_android_stop() {
            dockdroid::stop_container();
            os.android_fb_valid = false;
            force_repaint = true;
        }
        if let Some(pkg) = os.take_android_launch() {
            if pkg.is_empty() {
                dockdroid::spawn_preboot();
            } else {
                perf::boost_temporarily(4000);
                dockdroid::launch_app(pkg);
            }
        }

        // 4. Present ke jendela WSLg native secara tear-free (4 buffer + wl_surface.frame vsync).
        let os_dirty = os.tick() || force_repaint || frame_under_shell;
        if os_dirty {
            if android_fb_stale && os.android_fb_valid {
                let w_us = os_w as usize;
                let h_copy = (os.android_fb.height as usize).min((nav_y - STATUS_H).max(0) as usize);
                let src_off = (STATUS_H as usize) * w_us;
                let n_px = h_copy * w_us;
                os.android_fb.pixels[..n_px].copy_from_slice(&bb.pixels[src_off..src_off + n_px]);
                android_fb_stale = false;
            }
            os.render(&mut bb);
            shell_over_android |= os.shell_overlaps_android();
            pending_present = true;
            host.hover_dirty = false;
        } else if android_updated || host.hover_dirty {
            pending_present = true;
            host.hover_dirty = false;
        }
        if pending_present && host.can_present(&shm) {
            if let Some(s) = shm.as_mut() {
                if let Some(bid) = s.write_frame_scaled(&bb.pixels, os_w, os_h, host.hover_btn, host.maximized) {
                    host.present(bid);
                    pending_present = false;
                }
            }
        }
        if wl_committed {
            compositor.finish_frame();
        }
        host.flush();

        // 5. Event-driven poll() pada socket WSLg + EmbeddedCompositor.
        wl_fds.clear();
        compositor.collect_poll_fds(&mut wl_fds);
        pfds.clear();
        pfds.push(PollFd { fd: host.stream.as_raw_fd(), events: POLLIN, revents: 0 });
        for &(fd, ev) in &wl_fds {
            pfds.push(PollFd { fd, events: ev, revents: 0 });
        }
        let budget_ms: u64 = if os_dirty || android_updated || pending_present { 8 } else { 40 };
        let elapsed_ms = frame_start.elapsed().as_millis() as u64;
        let timeout_ms = budget_ms.saturating_sub(elapsed_ms).max(1) as c_int;
        unsafe { poll(pfds.as_mut_ptr(), pfds.len(), timeout_ms) };
    }

    dockdroid::stop_container();
    let _ = Duration::from_millis(0);
    Ok(())
}
