//! Native Windows 60 FPS Preview untuk Mini OS (`os-ui`).
//! Mendukung Maximize, Resize, dan F11 Fullscreen dengan rasio 9:16 proporsional.

#![windows_subsystem = "windows"]

mod hot;

use std::ffi::c_void;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use hot::HotUi;
use os_ui::canvas::Backbuffer;
use os_ui::mini::MiniOs;
use os_ui::{PointerEvent, SystemAction};

/// Kanvas untuk `MINI_OS_PANEL=1080x2400` (ukuran panel HP yang ditiru); bawaan 720x1280.
static KANVAS: std::sync::LazyLock<(i32, i32)> = std::sync::LazyLock::new(|| {
    let panel = std::env::var("MINI_OS_PANEL").ok();
    let (w, h) = panel.as_deref().and_then(|p| p.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((720, 1280));
    let (w, h) = os_hal::device::Device::default().canvas(w, h);
    (w as i32, h as i32)
});
const INIT_WIN_W: i32 = 450;
const INIT_WIN_H: i32 = 800;

const WS_OVERLAPPED: u32 = 0x0000_0000;
const WS_CAPTION: u32 = 0x00C0_0000;
const WS_SYSMENU: u32 = 0x0008_0000;
const WS_THICKFRAME: u32 = 0x0004_0000;
const WS_MINIMIZEBOX: u32 = 0x0002_0000;
const WS_MAXIMIZEBOX: u32 = 0x0001_0000;
const WS_VISIBLE: u32 = 0x1000_0000;
const WS_POPUP: u32 = 0x8000_0000;
const WS_OVERLAPPEDWINDOW: u32 =
    WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX;

const CW_USEDEFAULT: i32 = -0x8000_0000;
const GWL_STYLE: i32 = -16;
const GWLP_USERDATA: i32 = -21;

const WM_DESTROY: u32 = 0x0002;
const WM_SIZE: u32 = 0x0005;
const WM_PAINT: u32 = 0x000F;
const WM_KEYDOWN: u32 = 0x0100;
const WM_MOUSEMOVE: u32 = 0x0200;
const WM_LBUTTONDOWN: u32 = 0x0201;
const WM_LBUTTONUP: u32 = 0x0202;
const WM_MOUSEWHEEL: u32 = 0x020A;
const WM_MOUSEHWHEEL: u32 = 0x020E;

const VK_F11: usize = 0x7A;
const PM_REMOVE: u32 = 0x0001;
const CS_OWNDC: u32 = 0x0020;
const IDC_ARROW: usize = 32512;
const DIB_RGB_COLORS: u32 = 0;
const SRCCOPY: u32 = 0x00CC_0020;
const HALFTONE: i32 = 4;
const SM_CXSCREEN: i32 = 0;
const SM_CYSCREEN: i32 = 1;
const SWP_FRAMECHANGED: u32 = 0x0020;
const SWP_NOZORDER: u32 = 0x0004;

type Hwnd = *mut c_void;
type Hdc = *mut c_void;
type Hinstance = *mut c_void;
type WndProc = extern "system" fn(Hwnd, u32, usize, isize) -> isize;

#[repr(C)]
struct WndClassExW {
    cb_size: u32,
    style: u32,
    lpfn_wnd_proc: WndProc,
    cb_cls_extra: i32,
    cb_wnd_extra: i32,
    h_instance: Hinstance,
    h_icon: *mut c_void,
    h_cursor: *mut c_void,
    hbr_background: *mut c_void,
    lpsz_menu_name: *const u16,
    lpsz_class_name: *const u16,
    h_icon_sm: *mut c_void,
}

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[repr(C)]
struct Msg {
    hwnd: Hwnd,
    message: u32,
    w_param: usize,
    l_param: isize,
    time: u32,
    pt: Point,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct BitmapInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

#[repr(C)]
struct BitmapInfo {
    bmi_header: BitmapInfoHeader,
    bmi_colors: [u32; 1],
}

#[link(name = "user32")]
extern "system" {
    fn RegisterClassExW(lpwcx: *const WndClassExW) -> u16;
    fn CreateWindowExW(
        dw_ex_style: u32,
        lp_class_name: *const u16,
        lp_window_name: *const u16,
        dw_style: u32,
        x: i32,
        y: i32,
        n_width: i32,
        n_height: i32,
        h_wnd_parent: Hwnd,
        h_menu: *mut c_void,
        h_instance: Hinstance,
        lp_param: *mut c_void,
    ) -> Hwnd;
    fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
    fn PeekMessageW(lp_msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32, remove: u32) -> i32;
    fn TranslateMessage(lp_msg: *const Msg) -> i32;
    fn DispatchMessageW(lp_msg: *const Msg) -> isize;
    fn PostQuitMessage(exit_code: i32);
    fn LoadCursorW(h_instance: Hinstance, lp_cursor_name: usize) -> *mut c_void;
    fn AdjustWindowRect(lp_rect: *mut Rect, dw_style: u32, b_menu: i32) -> i32;
    fn GetDC(hwnd: Hwnd) -> Hdc;
    fn ReleaseDC(hwnd: Hwnd, hdc: Hdc) -> i32;
    fn ValidateRect(hwnd: Hwnd, lp_rect: *const Rect) -> i32;
    fn SetCapture(hwnd: Hwnd) -> Hwnd;
    fn ReleaseCapture() -> i32;
    fn GetWindowLongPtrW(hwnd: Hwnd, n_index: i32) -> isize;
    fn SetWindowLongPtrW(hwnd: Hwnd, n_index: i32, dw_new_long: isize) -> isize;
    fn GetWindowRect(hwnd: Hwnd, lp_rect: *mut Rect) -> i32;
    fn SetWindowPos(
        hwnd: Hwnd,
        hwnd_insert_after: Hwnd,
        x: i32,
        y: i32,
        cx: i32,
        cy: i32,
        u_flags: u32,
    ) -> i32;
    fn GetSystemMetrics(n_index: i32) -> i32;
    fn FillRect(hdc: Hdc, lprc: *const Rect, hbr: *mut c_void) -> i32;
}

#[link(name = "gdi32")]
extern "system" {
    fn CreateSolidBrush(color: u32) -> *mut c_void;
    fn DeleteObject(ho: *mut c_void) -> i32;
    fn SetStretchBltMode(hdc: Hdc, mode: i32) -> i32;
    fn SetBrushOrgEx(hdc: Hdc, x: i32, y: i32, lppt: *mut Point) -> i32;
    fn StretchDIBits(
        hdc: Hdc,
        x_dest: i32,
        y_dest: i32,
        dest_width: i32,
        dest_height: i32,
        x_src: i32,
        y_src: i32,
        src_width: i32,
        src_height: i32,
        lp_bits: *const c_void,
        lpbmi: *const BitmapInfo,
        i_usage: u32,
        rop: u32,
    ) -> i32;
}

enum UiBackend {
    Hot(HotUi),
    Static(MiniOs),
}

impl UiBackend {
    fn handle_pointer(&mut self, kind: u32, x: i32, y: i32) {
        match self {
            UiBackend::Hot(h) => h.send_event(kind, x, y),
            UiBackend::Static(os) => {
                let ev = match kind {
                    0 => PointerEvent::Down { x, y },
                    1 => PointerEvent::Move { x, y },
                    2 => PointerEvent::Up { x, y },
                    _ => PointerEvent::Hover { x, y },
                };
                os.handle_event(ev);
            }
        }
    }

    fn tick(&mut self) -> bool {
        match self {
            UiBackend::Hot(h) => h.tick(),
            UiBackend::Static(os) => os.tick(),
        }
    }

    fn render(&mut self, bb: &mut Backbuffer) {
        match self {
            UiBackend::Hot(h) => h.render(&mut bb.pixels),
            UiBackend::Static(os) => os.render(bb),
        }
    }

    fn poll_reload(&mut self) -> bool {
        match self {
            UiBackend::Hot(h) => h.poll_reload(KANVAS.0, KANVAS.1),
            UiBackend::Static(_) => {
                if let Some(h) = HotUi::discover(KANVAS.0, KANVAS.1) {
                    *self = UiBackend::Hot(h);
                    true
                } else {
                    false
                }
            }
        }
    }

    fn should_quit(&mut self) -> bool {
        match self {
            UiBackend::Hot(h) => matches!(h.take_action(), 1 | 2),
            UiBackend::Static(os) => matches!(os.take_system_action(), SystemAction::Reboot | SystemAction::Poweroff),
        }
    }
}

struct AppState {
    ui: UiBackend,
    bb: Backbuffer,
    win_w: i32,
    win_h: i32,
    fullscreen: bool,
    saved_rect: Rect,
    dragging: bool,
    wheel_dragging: bool,
    wheel_x: i32,
    wheel_y: i32,
    wheel_last: Instant,
    running: bool,
    needs_clear_bg: bool,
    force_present: bool,
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Menghitung kotak tengah berasio 9:16 di dalam ukuran jendela saat ini.
fn viewport_rect(win_w: i32, win_h: i32) -> (i32, i32, i32, i32) {
    let w = win_w.max(1);
    let h = win_h.max(1);
    // Target rasio KANVAS.0 : KANVAS.1 = kanvas
    if w * KANVAS.1 > h * KANVAS.0 {
        let vw = (h * KANVAS.0) / KANVAS.1;
        let vx = (w - vw) / 2;
        (vx, 0, vw.max(1), h)
    } else {
        let vh = (w * KANVAS.1) / KANVAS.0;
        let vy = (h - vh) / 2;
        (0, vy, w, vh.max(1))
    }
}

fn scale_mouse(l_param: isize, win_w: i32, win_h: i32) -> (i32, i32) {
    let mx = (l_param & 0xFFFF) as i16 as i32;
    let my = ((l_param >> 16) & 0xFFFF) as i16 as i32;
    let (vx, vy, vw, vh) = viewport_rect(win_w, win_h);
    let x = (((mx - vx) * KANVAS.0) / vw).clamp(0, KANVAS.0 - 1);
    let y = (((my - vy) * KANVAS.1) / vh).clamp(0, KANVAS.1 - 1);
    (x, y)
}

fn toggle_fullscreen(hwnd: Hwnd, state: &mut AppState) {
    if !state.fullscreen {
        unsafe {
            GetWindowRect(hwnd, &mut state.saved_rect);
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as isize);
            SetWindowPos(hwnd, ptr::null_mut(), 0, 0, sw, sh, SWP_FRAMECHANGED | SWP_NOZORDER);
        }
        state.fullscreen = true;
    } else {
        let r = state.saved_rect;
        unsafe {
            SetWindowLongPtrW(hwnd, GWL_STYLE, (WS_OVERLAPPEDWINDOW | WS_VISIBLE) as isize);
            SetWindowPos(
                hwnd,
                ptr::null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_FRAMECHANGED | SWP_NOZORDER,
            );
        }
        state.fullscreen = false;
    }
    state.needs_clear_bg = true;
    state.force_present = true;
}

fn end_wheel_drag(state: &mut AppState) {
    if state.wheel_dragging {
        state.wheel_dragging = false;
        state.ui.handle_pointer(2, state.wheel_x, state.wheel_y);
    }
}

extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize {
    let state_ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut AppState };

    if !state_ptr.is_null() {
        let state = unsafe { &mut *state_ptr };
        match msg {
            WM_SIZE => {
                let w = (l_param & 0xFFFF) as i16 as i32;
                let h = ((l_param >> 16) & 0xFFFF) as i16 as i32;
                if w > 0 && h > 0 {
                    state.win_w = w;
                    state.win_h = h;
                    state.needs_clear_bg = true;
                    state.force_present = true;
                }
                return 0;
            }
            WM_KEYDOWN if w_param == VK_F11 => {
                toggle_fullscreen(hwnd, state);
                return 0;
            }
            WM_LBUTTONDOWN => {
                end_wheel_drag(state);
                unsafe { SetCapture(hwnd) };
                state.dragging = true;
                let (x, y) = scale_mouse(l_param, state.win_w, state.win_h);
                state.ui.handle_pointer(0, x, y);
                return 0;
            }
            WM_MOUSEWHEEL => {
                let delta = (w_param >> 16) as i16;
                if !state.wheel_dragging {
                    state.wheel_dragging = true;
                    state.wheel_x = KANVAS.0 / 2;
                    state.wheel_y = KANVAS.1 / 2;
                    state.ui.handle_pointer(0, state.wheel_x, state.wheel_y);
                }
                state.wheel_y += (delta as f32 * 0.45) as i32;
                state.wheel_last = Instant::now();
                state.ui.handle_pointer(1, state.wheel_x, state.wheel_y);
                return 0;
            }
            WM_MOUSEHWHEEL => {
                let delta = (w_param >> 16) as i16;
                if !state.wheel_dragging {
                    state.wheel_dragging = true;
                    state.wheel_x = KANVAS.0 / 2;
                    state.wheel_y = KANVAS.1 / 2;
                    state.ui.handle_pointer(0, state.wheel_x, state.wheel_y);
                }
                state.wheel_x -= (delta as f32 * 0.6) as i32;
                state.wheel_last = Instant::now();
                state.ui.handle_pointer(1, state.wheel_x, state.wheel_y);
                return 0;
            }
            WM_MOUSEMOVE => {
                let (x, y) = scale_mouse(l_param, state.win_w, state.win_h);
                if state.dragging {
                    state.ui.handle_pointer(1, x, y);
                } else {
                    state.ui.handle_pointer(3, x, y);
                }
                return 0;
            }
            WM_LBUTTONUP => {
                if state.dragging {
                    unsafe { ReleaseCapture() };
                    state.dragging = false;
                    let (x, y) = scale_mouse(l_param, state.win_w, state.win_h);
                    state.ui.handle_pointer(2, x, y);
                }
                return 0;
            }
            WM_PAINT => {
                state.force_present = true;
                unsafe { ValidateRect(hwnd, ptr::null()) };
                return 0;
            }
            WM_DESTROY => {
                state.running = false;
                unsafe { PostQuitMessage(0) };
                return 0;
            }
            _ => {}
        }
    } else if msg == WM_DESTROY {
        unsafe { PostQuitMessage(0) };
        return 0;
    }

    unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
}

fn present_gdi(hdc: Hdc, state: &mut AppState, bmi: &BitmapInfo) {
    if state.needs_clear_bg {
        let bg_rect = Rect {
            left: 0,
            top: 0,
            right: state.win_w,
            bottom: state.win_h,
        };
        unsafe {
            let brush = CreateSolidBrush(0x0009_0D16);
            FillRect(hdc, &bg_rect, brush);
            DeleteObject(brush);
        }
        state.needs_clear_bg = false;
    }

    let (vx, vy, vw, vh) = viewport_rect(state.win_w, state.win_h);
    unsafe {
        StretchDIBits(
            hdc,
            vx,
            vy,
            vw,
            vh,
            0,
            0,
            KANVAS.0,
            KANVAS.1,
            state.bb.pixels.as_ptr() as *const c_void,
            bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        );
    }
}

fn main() {
    let class_name = to_wide("MiniOsPreview");
    let title = to_wide("MINI OS — Fluent 2 Tiles 60 FPS Preview (F11 Fullscreen)");

    let style = WS_OVERLAPPEDWINDOW | WS_VISIBLE;
    let mut rect = Rect {
        left: 0,
        top: 0,
        right: INIT_WIN_W,
        bottom: INIT_WIN_H,
    };
    unsafe { AdjustWindowRect(&mut rect, style, 0) };

    let wc = WndClassExW {
        cb_size: std::mem::size_of::<WndClassExW>() as u32,
        style: CS_OWNDC,
        lpfn_wnd_proc: wnd_proc,
        cb_cls_extra: 0,
        cb_wnd_extra: 0,
        h_instance: ptr::null_mut(),
        h_icon: ptr::null_mut(),
        h_cursor: unsafe { LoadCursorW(ptr::null_mut(), IDC_ARROW) },
        hbr_background: ptr::null_mut(),
        lpsz_menu_name: ptr::null(),
        lpsz_class_name: class_name.as_ptr(),
        h_icon_sm: ptr::null_mut(),
    };

    unsafe { RegisterClassExW(&wc) };

    let hwnd = unsafe {
        CreateWindowExW(
            0,
            class_name.as_ptr(),
            title.as_ptr(),
            style,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            rect.right - rect.left,
            rect.bottom - rect.top,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };

    let ui = if let Some(h) = HotUi::discover(KANVAS.0, KANVAS.1) {
        UiBackend::Hot(h)
    } else {
        let mut os = MiniOs::new(KANVAS.0, KANVAS.1, "MINI OS 60FPS");
        os.showcase_widgets();
        if std::env::args().any(|a| a == "--contoh") {
            os.mode_contoh();
        }
        UiBackend::Static(os)
    };

    let mut state = Box::new(AppState {
        ui,
        bb: Backbuffer::new(KANVAS.0 as u32, KANVAS.1 as u32),
        win_w: INIT_WIN_W,
        win_h: INIT_WIN_H,
        fullscreen: false,
        saved_rect: rect,
        dragging: false,
        wheel_dragging: false,
        wheel_x: KANVAS.0 / 2,
        wheel_y: KANVAS.1 / 2,
        wheel_last: Instant::now(),
        running: true,
        needs_clear_bg: true,
        force_present: true,
    });

    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&mut *state as *mut AppState) as isize);
    }

    let hdc = unsafe { GetDC(hwnd) };
    unsafe {
        SetStretchBltMode(hdc, HALFTONE);
        SetBrushOrgEx(hdc, 0, 0, ptr::null_mut());
    }

    let bmi = BitmapInfo {
        bmi_header: BitmapInfoHeader {
            bi_size: std::mem::size_of::<BitmapInfoHeader>() as u32,
            bi_width: KANVAS.0,
            bi_height: -KANVAS.1,
            bi_planes: 1,
            bi_bit_count: 32,
            bi_compression: 0,
            bi_size_image: 0,
            bi_x_pels_per_meter: 0,
            bi_y_pels_per_meter: 0,
            bi_clr_used: 0,
            bi_clr_important: 0,
        },
        bmi_colors: [0],
    };

    state.ui.render(&mut state.bb);
    present_gdi(hdc, &mut state, &bmi);

    let mut msg = Msg {
        hwnd: ptr::null_mut(),
        message: 0,
        w_param: 0,
        l_param: 0,
        time: 0,
        pt: Point { x: 0, y: 0 },
    };

    let frame_dur = Duration::from_micros(16_666);

    while state.running {
        let frame_start = Instant::now();

        while unsafe { PeekMessageW(&mut msg, ptr::null_mut(), 0, 0, PM_REMOVE) } != 0 {
            unsafe {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }

        if state.wheel_dragging && state.wheel_last.elapsed() >= Duration::from_millis(90) {
            end_wheel_drag(&mut state);
        }

        if state.ui.should_quit() {
            state.running = false;
        }

        let reloaded = state.ui.poll_reload();
        let ticked = state.ui.tick() || reloaded;
        if ticked {
            state.ui.render(&mut state.bb);
        }
        if ticked || state.force_present {
            state.force_present = false;
            present_gdi(hdc, &mut state, &bmi);
        }

        let elapsed = frame_start.elapsed();
        if elapsed < frame_dur {
            thread::sleep(frame_dur - elapsed);
        }
    }

    unsafe { ReleaseDC(hwnd, hdc) };
}
