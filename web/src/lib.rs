//! WriteThen's C interface for a web page. The page (`page/`) calls the `wt_` functions of the
//! `writethen-ffi` crate, which this module re-exports, and gives strings and bytes through
//! `web_alloc`; text is measured by three functions the page gives the module.
#![cfg(target_arch = "wasm32")]

use std::alloc::{Layout, alloc_zeroed, dealloc};
use std::ffi::{CStr, c_char, c_void};

use writethen_ffi::{WtMerge, WtMetrics, WtRichText, WtSession};

#[link(wasm_import_module = "page")]
unsafe extern "C" {
    /// The width of a character in points; `font` is a UTF-8 string of `len` bytes.
    fn measure(font: *const u8, len: usize, size: u32, style: u32, c: u32) -> f64;
    /// The same for a text that is seen as one character, `text_len` bytes of UTF-8.
    fn measure_text(
        font: *const u8,
        len: usize,
        size: u32,
        style: u32,
        text: *const u8,
        text_len: usize,
    ) -> f64;
    /// How far the font reaches above (`below` 0) or below (1) the baseline, in points.
    fn reach(font: *const u8, len: usize, size: u32, style: u32, below: u32) -> f64;
}

extern "C" fn advance(_: *mut c_void, font: *const c_char, size: u16, style: u8, c: u32) -> f64 {
    let font = unsafe { CStr::from_ptr(font) }.to_bytes();
    unsafe { measure(font.as_ptr(), font.len(), size.into(), style.into(), c) }
}

extern "C" fn cluster_advance(
    _: *mut c_void,
    font: *const c_char,
    size: u16,
    style: u8,
    text: *const c_char,
) -> f64 {
    let [font, text] = [font, text].map(|s| unsafe { CStr::from_ptr(s) }.to_bytes());
    unsafe { measure_text(font.as_ptr(), font.len(), size.into(), style.into(), text.as_ptr(), text.len()) }
}

extern "C" fn vertical(
    _: *mut c_void,
    font: *const c_char,
    size: u16,
    style: u8,
    ascent: *mut f64,
    descent: *mut f64,
) {
    let font = unsafe { CStr::from_ptr(font) }.to_bytes();
    unsafe {
        *ascent = reach(font.as_ptr(), font.len(), size.into(), style.into(), 0);
        *descent = reach(font.as_ptr(), font.len(), size.into(), style.into(), 1);
    }
}

fn metrics() -> WtMetrics {
    WtMetrics { context: std::ptr::null_mut(), advance, vertical, cluster_advance: Some(cluster_advance) }
}

/// A new, empty document for a region: see `wt_session_new_for`.
///
/// # Safety
/// `region` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_new(region: *const c_char) -> *mut WtSession {
    unsafe { writethen_ffi::wt_session_new_for(region, metrics()) }
}

/// Opens a WriteNow 4 document; null if it cannot be read.
///
/// # Safety
/// `data` must point at `len` bytes from `web_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_open(data: *const u8, len: usize) -> *mut WtSession {
    unsafe { writethen_ffi::wt_session_open(data, len, metrics()) }
}

/// A new document after the default one: see `wt_session_new_from`.
///
/// # Safety
/// `data` must point at `len` bytes from `web_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_new_from(data: *const u8, len: usize) -> *mut WtSession {
    unsafe { writethen_ffi::wt_session_new_from(data, len, metrics()) }
}

/// Opens a text file: see `wt_session_open_text`.
///
/// # Safety
/// `text` and `region` must be NUL-terminated strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_open_text(
    text: *const c_char,
    line_breaks: i32,
    region: *const c_char,
) -> *mut WtSession {
    unsafe { writethen_ffi::wt_session_open_text(text, line_breaks, region, metrics()) }
}

/// The same as a new document after the default one: see `wt_session_open_text_like`.
///
/// # Safety
/// `data` must point at `len` bytes from `web_alloc`, and `text` be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_open_text_like(
    data: *const u8,
    len: usize,
    text: *const c_char,
    line_breaks: i32,
) -> *mut WtSession {
    unsafe { writethen_ffi::wt_session_open_text_like(data, len, text, line_breaks, metrics()) }
}

/// Opens an RTF or Word file: see `wt_rich_open`.
///
/// # Safety
/// `rich` must come from `wt_rich_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_rich_open(rich: *mut WtRichText) -> *mut WtSession {
    unsafe { writethen_ffi::wt_rich_open(rich, metrics()) }
}

/// What Show Clipboard shows: see `wt_clipboard_session`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_clipboard(session: *mut WtSession) -> *mut WtSession {
    unsafe { writethen_ffi::wt_clipboard_session(session, metrics()) }
}

/// Starts a merge: see `wt_merge_new`.
///
/// # Safety
/// `letter` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_merge(letter: *mut WtSession, from: i32, to: i32) -> *mut WtMerge {
    unsafe { writethen_ffi::wt_merge_new(letter, from, to, metrics()) }
}

fn layout(len: usize) -> Layout {
    Layout::from_size_align(len.max(1), 8).expect("a size that fits in memory")
}

/// Room for `len` bytes that the page fills; give it back with `web_free`.
#[unsafe(no_mangle)]
pub extern "C" fn web_alloc(len: usize) -> *mut u8 {
    unsafe { alloc_zeroed(layout(len)) }
}

/// # Safety
/// `data` must come from `web_alloc(len)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn web_free(data: *mut u8, len: usize) {
    if !data.is_null() {
        unsafe { dealloc(data, layout(len)) };
    }
}
