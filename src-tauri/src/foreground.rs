//! Brings the main window to the front on Windows (doc-1 §6.5). A double copy asks for the window
//! while another app has the focus, and Windows lets only the foreground thread hand the focus
//! away. Tauri's `set_focus` gets past that by pressing Alt, which lands in that other app: its menu
//! opens and eats the next keys, and the window sometimes stays behind anyway (TASK-41). Here the
//! main thread joins the foreground thread's input for the moment of the switch instead.

use std::ffi::c_void;
use std::ptr;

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

/// Makes `hwnd` the foreground window, or flashes its taskbar button when Windows still refuses.
/// Called on the thread that owns `hwnd`, whose input is the one joined to the foreground thread.
pub fn bring_to_front(hwnd: Hwnd) {
    // SAFETY: `hwnd` is the main window's handle and the calls only read or change which window is
    // in front. The input stays joined only around the two calls in between: while joined, the
    // switch waits on the foreground app, so an app that stopped answering would hold up this
    // thread too. One that Windows already takes for hung is not joined at all; one that stops
    // answering between the check and the switch still can.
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
