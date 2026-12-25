//! Native Windows window integration.
//!
//! Slint owns rendering; this module applies the small set of native window
//! styles needed to make bezland behave like a desktop island.

use std::ffi::c_void;

type Hwnd = *mut c_void;
type Bool = i32;
type Int = i32;
type Uint = u32;
type LongPtr = isize;

const GWL_STYLE: Int = -16;
const GWL_EXSTYLE: Int = -20;
const WS_OVERLAPPEDWINDOW: LongPtr = 0x00CF_0000;
const WS_POPUP: LongPtr = 0x8000_0000u32 as LongPtr;
const WS_EX_TOOLWINDOW: LongPtr = 0x0000_0080;
const HWND_TOPMOST: Hwnd = -1isize as Hwnd;
const HWND_NOTOPMOST: Hwnd = -2isize as Hwnd;
const SWP_NOACTIVATE: Uint = 0x0010;
const SWP_SHOWWINDOW: Uint = 0x0040;
const SWP_FRAMECHANGED: Uint = 0x0020;
const SM_CXSCREEN: Int = 0;
const WINDOW_WIDTH: Int = 440;
const WINDOW_HEIGHT: Int = 150;
const TOP_OFFSET: Int = 8;
const WM_NCLBUTTONDOWN: Uint = 0x00A1;
const HTCAPTION: usize = 2;

#[link(name = "user32")]
unsafe extern "system" {
    fn FindWindowW(class_name: *const u16, window_name: *const u16) -> Hwnd;
    fn GetWindowLongPtrW(hwnd: Hwnd, index: Int) -> LongPtr;
    fn SetWindowLongPtrW(hwnd: Hwnd, index: Int, value: LongPtr) -> LongPtr;
    fn SetWindowPos(
        hwnd: Hwnd,
        insert_after: Hwnd,
        x: Int,
        y: Int,
        width: Int,
        height: Int,
        flags: Uint,
    ) -> Bool;
    fn GetSystemMetrics(index: Int) -> Int;
    fn ReleaseCapture() -> Bool;
    fn SendMessageW(hwnd: Hwnd, message: Uint, wparam: usize, lparam: isize) -> isize;
}

fn find_window() -> Hwnd {
    let title: Vec<u16> = "bezland\0".encode_utf16().collect();
    // SAFETY: title is a valid, null-terminated UTF-16 string.
    unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }
}

/// Converts the Slint window into a compact, borderless, always-on-top island.
pub fn configure_window(always_on_top: bool) -> bool {
    // SAFETY: The returned handle is checked before use.
    unsafe {
        let hwnd = find_window();
        if hwnd.is_null() {
            tracing::warn!("Could not find the bezland window; native styling skipped");
            return false;
        }

        let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SetWindowLongPtrW(hwnd, GWL_STYLE, (style & !WS_OVERLAPPEDWINDOW) | WS_POPUP);

        let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_TOOLWINDOW);

        let screen_width = GetSystemMetrics(SM_CXSCREEN);
        let x = (screen_width - WINDOW_WIDTH) / 2;
        let positioned = SetWindowPos(
            hwnd,
            if always_on_top {\n                HWND_TOPMOST\n            } else {\n                HWND_NOTOPMOST\n            },
            x,
            TOP_OFFSET,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            SWP_NOACTIVATE | SWP_SHOWWINDOW | SWP_FRAMECHANGED,
        );

        if positioned == 0 {
            tracing::warn!("Windows refused to position the bezland island");
            return false;
        }

        tracing::info!("Native island window configured");
        true
    }
}

/// Starts the standard Windows window-move interaction for the island.
pub fn start_drag() {
    // SAFETY: The handle is checked and the message parameters are the
    // documented WM_NCLBUTTONDOWN / HTCAPTION combination.
    unsafe {
        let hwnd = find_window();
        if hwnd.is_null() {
            return;
        }
        ReleaseCapture();
        SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION, 0);
    }
}


/// Updates the native z-order without activating the island.
pub fn set_always_on_top(enabled: bool) {
    // SAFETY: The handle is checked before calling SetWindowPos.
    unsafe {
        let hwnd = find_window();
        if hwnd.is_null() {
            return;
        }
        let insert_after = if enabled {\n            HWND_TOPMOST\n        } else {\n            HWND_NOTOPMOST\n        };
        SetWindowPos(\n            hwnd,\n            insert_after,\n            0,\n            0,\n            0,\n            0,\n            0x0001 | 0x0002 | SWP_NOACTIVATE,\n        );
    }
}
