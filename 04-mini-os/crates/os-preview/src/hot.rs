//! Win32 Shadow-Copy DLL Hot Reloader untuk `os_ui_hot.dll`.

use std::ffi::c_void;
use std::fs;
use std::path::PathBuf;
use std::ptr;
use std::time::{Instant, SystemTime};

type Hmodule = *mut c_void;

type FnCreate = unsafe extern "C" fn(i32, i32) -> *mut c_void;
type FnDestroy = unsafe extern "C" fn(*mut c_void);
type FnEvent = unsafe extern "C" fn(*mut c_void, u32, i32, i32);
type FnTick = unsafe extern "C" fn(*mut c_void) -> bool;
type FnRender = unsafe extern "C" fn(*mut c_void, *mut u32, usize);
type FnAction = unsafe extern "C" fn(*mut c_void) -> u32;

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(lp_lib_file_name: *const u16) -> Hmodule;
    fn FreeLibrary(h_lib_module: Hmodule) -> i32;
    fn GetProcAddress(h_module: Hmodule, lp_proc_name: *const u8) -> *const c_void;
}

pub struct HotUi {
    dll_path: PathBuf,
    last_mod: Option<SystemTime>,
    last_check: Instant,
    gen: u64,
    module: Hmodule,
    ctx: *mut c_void,
    shadow_path: Option<PathBuf>,
    fn_create: Option<FnCreate>,
    fn_destroy: Option<FnDestroy>,
    fn_event: Option<FnEvent>,
    fn_tick: Option<FnTick>,
    fn_render: Option<FnRender>,
    fn_action: Option<FnAction>,
}

impl HotUi {
    pub fn discover(w: i32, h: i32) -> Option<Self> {
        // Hanya bila diminta: DLL yang tertinggal di target/ bisa jauh lebih tua dari build ini.
        if !std::env::args().any(|a| a == "--hot") {
            return None;
        }
        let dll_path = find_hot_dll()?;
        let mut me = Self {
            dll_path,
            last_mod: None,
            last_check: Instant::now(),
            gen: 0,
            module: ptr::null_mut(),
            ctx: ptr::null_mut(),
            shadow_path: None,
            fn_create: None,
            fn_destroy: None,
            fn_event: None,
            fn_tick: None,
            fn_render: None,
            fn_action: None,
        };
        if me.try_reload(w, h) {
            Some(me)
        } else {
            None
        }
    }

    pub fn poll_reload(&mut self, w: i32, h: i32) -> bool {
        if self.last_check.elapsed().as_millis() < 250 {
            return false;
        }
        self.last_check = Instant::now();
        let Ok(meta) = fs::metadata(&self.dll_path) else {
            return false;
        };
        let Ok(mtime) = meta.modified() else {
            return false;
        };
        if self.last_mod.map_or(true, |prev| mtime > prev) && meta.len() > 10_000 {
            return self.try_reload(w, h);
        }
        false
    }

    fn try_reload(&mut self, w: i32, h: i32) -> bool {
        let Ok(meta) = fs::metadata(&self.dll_path) else {
            return false;
        };
        let Ok(mtime) = meta.modified() else {
            return false;
        };

        self.gen += 1;
        let tmp = std::env::temp_dir().join(format!(
            "os_ui_hot_{}_{}.dll",
            std::process::id(),
            self.gen
        ));
        if fs::copy(&self.dll_path, &tmp).is_err() {
            return false;
        }

        let wide: Vec<u16> = tmp.to_string_lossy().encode_utf16().chain(Some(0)).collect();
        let new_mod = unsafe { LoadLibraryW(wide.as_ptr()) };
        if new_mod.is_null() {
            let _ = fs::remove_file(&tmp);
            return false;
        }

        unsafe {
            let p_create = GetProcAddress(new_mod, b"hot_create\0".as_ptr());
            let p_destroy = GetProcAddress(new_mod, b"hot_destroy\0".as_ptr());
            let p_event = GetProcAddress(new_mod, b"hot_event\0".as_ptr());
            let p_tick = GetProcAddress(new_mod, b"hot_tick\0".as_ptr());
            let p_render = GetProcAddress(new_mod, b"hot_render\0".as_ptr());
            let p_action = GetProcAddress(new_mod, b"hot_action\0".as_ptr());
            if p_create.is_null()
                || p_destroy.is_null()
                || p_event.is_null()
                || p_tick.is_null()
                || p_render.is_null()
                || p_action.is_null()
            {
                FreeLibrary(new_mod);
                let _ = fs::remove_file(&tmp);
                return false;
            }

            let fn_create: FnCreate = std::mem::transmute(p_create);
            let fn_destroy: FnDestroy = std::mem::transmute(p_destroy);
            let fn_event: FnEvent = std::mem::transmute(p_event);
            let fn_tick: FnTick = std::mem::transmute(p_tick);
            let fn_render: FnRender = std::mem::transmute(p_render);
            let fn_action: FnAction = std::mem::transmute(p_action);

            let new_ctx = fn_create(w, h);
            if new_ctx.is_null() {
                FreeLibrary(new_mod);
                let _ = fs::remove_file(&tmp);
                return false;
            }

            self.unload_current();
            self.module = new_mod;
            self.ctx = new_ctx;
            self.last_mod = Some(mtime);
            self.shadow_path = Some(tmp);
            self.fn_create = Some(fn_create);
            self.fn_destroy = Some(fn_destroy);
            self.fn_event = Some(fn_event);
            self.fn_tick = Some(fn_tick);
            self.fn_render = Some(fn_render);
            self.fn_action = Some(fn_action);
        }
        true
    }

    fn unload_current(&mut self) {
        if let (Some(destroy), false) = (self.fn_destroy, self.ctx.is_null()) {
            unsafe { destroy(self.ctx) };
            self.ctx = ptr::null_mut();
        }
        if !self.module.is_null() {
            unsafe { FreeLibrary(self.module) };
            self.module = ptr::null_mut();
        }
        if let Some(old) = self.shadow_path.take() {
            let _ = fs::remove_file(old);
        }
    }

    pub fn send_event(&self, kind: u32, x: i32, y: i32) {
        if let Some(f) = self.fn_event {
            unsafe { f(self.ctx, kind, x, y) };
        }
    }

    pub fn tick(&self) -> bool {
        self.fn_tick.map_or(false, |f| unsafe { f(self.ctx) })
    }

    pub fn render(&self, pixels: &mut [u32]) {
        if let Some(f) = self.fn_render {
            unsafe { f(self.ctx, pixels.as_mut_ptr(), pixels.len()) };
        }
    }

    pub fn take_action(&self) -> u32 {
        self.fn_action.map_or(0, |f| unsafe { f(self.ctx) })
    }
}

impl Drop for HotUi {
    fn drop(&mut self) {
        self.unload_current();
    }
}

fn find_hot_dll() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let cand = dir.join("os_ui_hot.dll");
            if cand.exists() {
                return Some(cand);
            }
        }
    }
    let candidates = [
        "target/x86_64-pc-windows-gnu/dev-hot/os_ui_hot.dll",
        "target/x86_64-pc-windows-gnu/debug/os_ui_hot.dll",
        "target/x86_64-pc-windows-gnu/release/os_ui_hot.dll",
    ];
    for c in candidates {
        let p = PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    None
}
