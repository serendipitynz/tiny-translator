//! Brings the main window to the front on Windows (doc-1 §6.5). A double copy asks for the window
//! while another app has the focus, and Windows lets only the foreground thread hand the focus
//! away. Tauri's `set_focus` gets past that by pressing Alt, which lands in that other app: its menu
//! opens and eats the next keys, and the window sometimes stays behind anyway (TASK-41). Here a
//! thread of its own joins the foreground thread's input for the moment of the switch instead.
//!
//! Not the main thread: while joined, the switch waits on the app in front, and an app that stops
//! answering right after the copy — before Windows takes it for hung, about five seconds later —
//! would freeze the whole app with it (review on PR #35). Only the switching thread waits now.

use std::ffi::c_void;
use std::ptr;
use std::thread;

type Hwnd = *mut c_void;

// Declared here rather than through the `windows` crate, as in double_copy.rs: a few functions of
// user32 and kernel32, which the app links already, are not worth a crate.
#[link(name = "user32")]
unsafe extern "system" {
    fn GetForegroundWindow() -> Hwnd;
    fn SetForegroundWindow(hwnd: Hwnd) -> i32;
    fn BringWindowToTop(hwnd: Hwnd) -> i32;
    fn GetWindowThreadProcessId(hwnd: Hwnd, process_id: *mut u32) -> u32;
    fn IsHungAppWindow(hwnd: Hwnd) -> i32;
    fn AttachThreadInput(attach: u32, attach_to: u32, on: i32) -> i32;
    fn FlashWindowEx(info: *const FlashInfo) -> i32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetCurrentThreadId() -> u32;
}

/// `FLASHWINFO`.
#[repr(C)]
struct FlashInfo {
    size: u32,
    hwnd: Hwnd,
    flags: u32,
    count: u32,
    timeout: u32,
}

const FLASHW_TRAY: u32 = 0x2;
const FLASHW_TIMERNOFG: u32 = 0xC;

/// Makes the window `hwnd` (its address: a raw pointer cannot cross threads) the foreground window
/// on a thread of its own, or flashes its taskbar button when Windows still refuses. Returns at
/// once.
pub fn bring_to_front(hwnd: usize) {
    let spawned = thread::Builder::new()
        .name("foreground".into())
        .spawn(move || switch(hwnd as Hwnd));
    if let Err(err) = spawned {
        eprintln!("could not bring the window to the front: {err}");
    }
}

fn switch(hwnd: Hwnd) {
    // SAFETY: `hwnd` is the main window's handle and the calls only read or change which window is
    // in front. The input stays joined only around the two calls in between, which may wait on the
    // foreground app; an app Windows already takes for hung is not joined at all, so this thread
    // is not left waiting on it.
    unsafe {
        let front = GetForegroundWindow();
        if front == hwnd {
            return;
        }
        let front_thread = if front.is_null() {
            0
        } else {
            GetWindowThreadProcessId(front, ptr::null_mut())
        };
        let own_thread = GetCurrentThreadId();
        let joined = front_thread != 0
            && front_thread != own_thread
            && IsHungAppWindow(front) == 0
            && AttachThreadInput(own_thread, front_thread, 1) != 0;
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        if joined {
            AttachThreadInput(own_thread, front_thread, 0);
        }
        if GetForegroundWindow() != hwnd {
            let info = FlashInfo {
                size: size_of::<FlashInfo>() as u32,
                hwnd,
                flags: FLASHW_TRAY | FLASHW_TIMERNOFG,
                count: 0,
                timeout: 0,
            };
            FlashWindowEx(&info);
        }
    }
}
