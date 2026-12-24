//! Native Windows window integration.
//!
//! Slint owns rendering; this module applies the small set of native window
//! styles needed to make bezland behave like a desktop island.

use std::{ffi::c_void, iter};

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
const SWP_NOACTIVATE: Uint = 0x0010;
const SWP_SHOWWINDOW: Uint = 0x0040;
const SWP_FRAMECHANGED: Uint = 0x0020;
const SM_CXSCREEN: Int = 0;
const WINDOW_WIDTH: Int = 560;
const WINDOW_HEIGHT: Int = 150;
const TOP_OFFSET: Int = 8;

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
}

/// Converts the Slint window into a compact, borderless, always-on-top island.
///
/// The window is looked up by its stable title after Slint has created it.
pub fn configure_window() -> bool {
    let title: Vec<u16> = iter::once(b'e' as u16)
        .chain("bezland".encode_utf16())
        .chain(iter::once(0))
        .collect();

    // SAFETY: The title is a valid, null-terminated UTF-16 string. All handles
    // are checked before being passed to subsequent Win32 calls.
    unsafe {
        let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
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
            HWND_TOPMOST,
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
