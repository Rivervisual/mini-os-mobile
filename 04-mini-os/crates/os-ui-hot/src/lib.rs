use std::ffi::c_void;

use os_ui::canvas::Backbuffer;
use os_ui::mini::MiniOs;
use os_ui::{PointerEvent, SystemAction};

struct HotContext {
    os: MiniOs,
    bb: Backbuffer,
}

#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn WinMain(
    _hinst: *mut c_void,
    _hprev: *mut c_void,
    _cmd: *const u8,
    _show: i32,
) -> i32 {
    0
}

#[no_mangle]
pub extern "C" fn hot_create(w: i32, h: i32) -> *mut c_void {
    let ctx = Box::new(HotContext {
        os: MiniOs::new(w, h, "MINI OS HOT-RELOAD 60FPS"),
        bb: Backbuffer::new(w as u32, h as u32),
    });
    Box::into_raw(ctx) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn hot_destroy(ptr: *mut c_void) {
    if !ptr.is_null() {
        drop(Box::from_raw(ptr as *mut HotContext));
    }
}

#[no_mangle]
pub unsafe extern "C" fn hot_event(ptr: *mut c_void, kind: u32, x: i32, y: i32) {
    if ptr.is_null() {
        return;
    }
    let ctx = &mut *(ptr as *mut HotContext);
    let ev = match kind {
        0 => PointerEvent::Down { x, y },
        1 => PointerEvent::Move { x, y },
        2 => PointerEvent::Up { x, y },
        _ => PointerEvent::Hover { x, y },
    };
    ctx.os.handle_event(ev);
}

#[no_mangle]
pub unsafe extern "C" fn hot_tick(ptr: *mut c_void) -> bool {
    if ptr.is_null() {
        return false;
    }
    let ctx = &mut *(ptr as *mut HotContext);
    ctx.os.tick()
}

#[no_mangle]
pub unsafe extern "C" fn hot_render(ptr: *mut c_void, out_buf: *mut u32, out_len: usize) {
    if ptr.is_null() || out_buf.is_null() {
        return;
    }
    let ctx = &mut *(ptr as *mut HotContext);
    ctx.os.render(&mut ctx.bb);
    let n = out_len.min(ctx.bb.pixels.len());
    std::ptr::copy_nonoverlapping(ctx.bb.pixels.as_ptr(), out_buf, n);
}

#[no_mangle]
pub unsafe extern "C" fn hot_action(ptr: *mut c_void) -> u32 {
    if ptr.is_null() {
        return 0;
    }
    let ctx = &mut *(ptr as *mut HotContext);
    match ctx.os.take_system_action() {
        SystemAction::None => 0,
        SystemAction::Reboot => 1,
        SystemAction::Poweroff => 2,
    }
}
