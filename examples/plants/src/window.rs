//! Title bar that matches the design, and the app icon.

use eframe::egui::{Color32, ColorImage, pos2};
use raw_window_handle::HasWindowHandle;

#[cfg(windows)]
pub fn title_bar(window: &impl HasWindowHandle, dark: bool) {
    use raw_window_handle::RawWindowHandle;
    use std::ffi::c_void;
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(window: *mut c_void, attribute: u32, value: *const c_void, size: u32) -> i32;
    }
    let Ok(handle) = window.window_handle() else { return };
    if let RawWindowHandle::Win32(w) = handle.as_raw() {
        let value = i32::from(dark);
        // SAFETY: the handle belongs to this app's living window; 20 = DWMWA_USE_IMMERSIVE_DARK_MODE takes 4 bytes.
        unsafe { DwmSetWindowAttribute(w.hwnd.get() as *mut c_void, 20, (&raw const value).cast(), 4) };
    }
}

#[cfg(not(windows))]
pub fn title_bar(_window: &impl HasWindowHandle, _dark: bool) {}

/// Whether Windows is set to German.
#[cfg(windows)]
pub fn german() -> bool {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        safe fn GetUserDefaultUILanguage() -> u16;
    }
    GetUserDefaultUILanguage() & 0x3FF == 7
}

#[cfg(not(windows))]
pub fn german() -> bool {
    std::env::var("LANG").is_ok_and(|l| l.starts_with("de"))
}

/// Rounded green square with a light leaf, drawn at `n` × `n` pixels.
pub fn icon(n: usize) -> ColorImage {
    const FINE: usize = 4;
    let inside = |x: f32, y: f32| {
        let (dx, dy) = (((x - 0.5).abs() - 0.28).max(0.0), ((y - 0.5).abs() - 0.28).max(0.0));
        let square = dx.hypot(dy) <= 0.22;
        // The leaf is where two circles overlap; the stem continues its axis.
        let leaf = pos2(x, y).distance(pos2(0.30, 0.26)) < 0.48 && pos2(x, y).distance(pos2(0.76, 0.72)) < 0.48;
        let axis = (x + y - 1.02).abs() < 0.045 && x > 0.16 && x < 0.62;
        (square, leaf != axis)
    };
    let (bg, fg) = (crate::design::DATA[9], Color32::WHITE);
    let mut image = ColorImage::filled([n, n], Color32::TRANSPARENT);
    for (i, px) in image.pixels_mut().iter_mut().enumerate() {
        let (mut a, mut l) = (0, 0);
        for k in 0..FINE * FINE {
            let at = |p: usize, q: usize| (p as f32 + (q as f32 + 0.5) / FINE as f32) / n as f32;
            let (s, w) = inside(at(i % n, k % FINE), at(i / n, k / FINE));
            a += usize::from(s);
            l += usize::from(s && w);
        }
        if a > 0 {
            let c = crate::design::mix(fg, bg, l as f32 / a as f32);
            *px = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), (a * 255 / (FINE * FINE)) as u8);
        }
    }
    image
}
