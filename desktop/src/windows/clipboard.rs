//! The computer's clipboard: text, RTF and a picture for other programs, and everything for WriteThen's own
//! windows.

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::thread::sleep;
use std::time::Duration;

use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL};
use windows::Win32::Graphics::Gdi::HBITMAP;
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_ContainerFormatPng, IWICImagingFactory, WICBitmapEncoderNoCache,
    WICBitmapIgnoreAlpha,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, STREAM_SEEK_SET};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{CF_BITMAP, CF_HDROP, CF_UNICODETEXT};
use windows::Win32::UI::Shell::{DragQueryFileW, HDROP, SHCreateMemStream};
use windows::core::{PCWSTR, Result, w};

use super::{turns, web};
use crate::ask::{Clip, Found, base64, from_base64};

/// What WriteThen's windows give each other, in the page's own form.
const OWN: PCWSTR = w!("application/x-writethen");
const RTF: PCWSTR = w!("Rich Text Format");
/// As browsers and Office give a picture.
const PNG: PCWSTR = w!("PNG");
const TEXT: u32 = CF_UNICODETEXT.0 as u32;

/// Memory as Windows passes it from one to another.
pub struct Memory(pub HGLOBAL);

impl Memory {
    pub fn new(bytes: &[u8]) -> Result<Self> {
        // SAFETY: the memory is as large as what goes in.
        unsafe {
            let memory = GlobalAlloc(GMEM_MOVEABLE, bytes.len())?;
            GlobalLock(memory).cast::<u8>().copy_from_nonoverlapping(bytes.as_ptr(), bytes.len());
            let _ = GlobalUnlock(memory);
            Ok(Self(memory))
        }
    }

    /// All that it has, which may be more than was put in.
    pub fn bytes(&self) -> Option<Vec<u8>> {
        // SAFETY: it stays where it is while it is locked.
        unsafe {
            let start = GlobalLock(self.0).cast::<u8>();
            if start.is_null() {
                return None;
            }
            let bytes = std::slice::from_raw_parts(start, GlobalSize(self.0)).to_vec();
            let _ = GlobalUnlock(self.0);
            Some(bytes)
        }
    }
}

/// The clipboard, which one program has at a time.
struct Clipboard;

impl Clipboard {
    fn open() -> Result<Self> {
        let mut tries = 0;
        loop {
            // SAFETY: it is closed when this goes.
            match unsafe { OpenClipboard(Some(turns::window())) } {
                Ok(()) => return Ok(Self),
                Err(error) if tries == 30 => return Err(error),
                Err(_) => tries += 1,
            }
            sleep(Duration::from_millis(10));
        }
    }

    fn put(&self, format: u32, bytes: &[u8]) -> Result<()> {
        let Memory(memory) = Memory::new(bytes)?;
        // SAFETY: it is the clipboard's once that has it.
        unsafe {
            SetClipboardData(format, Some(HANDLE(memory.0)))
                .map(drop)
                .inspect_err(|_| drop(GlobalFree(Some(memory))))
        }
    }

    fn put_text(&self, text: &str) -> Result<()> {
        let text = text.replace('\n', "\r\n");
        self.put(TEXT, &text.encode_utf16().chain([0]).flat_map(u16::to_ne_bytes).collect::<Vec<_>>())
    }

    /// What there is in one form.
    fn get(&self, format: u32) -> Option<Vec<u8>> {
        // SAFETY: it is the clipboard's, and stays while this is open.
        Memory(HGLOBAL(unsafe { GetClipboardData(format) }.ok()?.0)).bytes()
    }

    fn text(&self) -> Option<String> {
        let units: Vec<_> =
            self.get(TEXT)?.as_chunks().0.iter().map(|two| u16::from_ne_bytes(*two)).collect();
        let text = units.split(|unit| *unit == 0).next().unwrap_or_default();
        Some(String::from_utf16_lossy(text).replace("\r\n", "\n"))
    }

    fn image(&self) -> Option<Vec<u8>> {
        self.get(named(PNG)).or_else(|| {
            // SAFETY: as above; it is a bitmap by its format.
            let bitmap = unsafe { GetClipboardData(CF_BITMAP.0.into()) }.ok()?;
            png(HBITMAP(bitmap.0)).ok()
        })
    }
}

impl Clipboard {
    /// The files that were copied in the Explorer.
    fn files(&self) -> Vec<PathBuf> {
        // SAFETY: as above; it is a list of files by its format, and says how long each name is.
        unsafe {
            let Ok(list) = GetClipboardData(CF_HDROP.0.into()) else { return Vec::new() };
            let list = HDROP(list.0);
            let name = |n| {
                let mut name = vec![0; DragQueryFileW(list, n, None) as usize + 1];
                let length = DragQueryFileW(list, n, Some(&mut name)) as usize;
                OsString::from_wide(&name[..length]).into()
            };
            (0..DragQueryFileW(list, u32::MAX, None)).map(name).collect()
        }
    }
}

impl Drop for Clipboard {
    fn drop(&mut self) {
        // SAFETY: it is open.
        let _ = unsafe { CloseClipboard() };
    }
}

fn named(format: PCWSTR) -> u32 {
    // SAFETY: with a text that is always there.
    unsafe { RegisterClipboardFormatW(format) }
}

/// Without the zeroes that some programs and Windows put behind it.
fn trimmed(mut bytes: Vec<u8>) -> Vec<u8> {
    bytes.truncate(bytes.iter().rposition(|byte| *byte != 0).map_or(0, |last| last + 1));
    bytes
}

pub fn put(Clip { all, text, rtf, image }: Clip) {
    let done = Clipboard::open().and_then(|clipboard| {
        // SAFETY: it is open, for a window of this thread.
        unsafe { EmptyClipboard()? };
        let (Some(all), Some(rtf)) = (all, rtf) else { return Ok(()) };
        clipboard.put(named(OWN), all.as_bytes())?;
        clipboard.put(named(RTF), &[rtf.as_bytes(), b"\0"].concat())?;
        // A program that finds text, even none, may look no further.
        match image {
            Some(image) => clipboard.put(named(PNG), &from_base64(&image)),
            None => clipboard.put_text(&text),
        }
    });
    if let Err(error) = done {
        eprintln!("writethen: the clipboard: {error}");
    }
}

pub async fn get() -> Found {
    let mut found = Found::default();
    let Ok(clipboard) = Clipboard::open() else { return found };
    let has = |format| unsafe { IsClipboardFormatAvailable(named(format)) }.is_ok();
    if has(OWN) {
        found.all = clipboard.get(named(OWN)).and_then(|all| String::from_utf8(trimmed(all)).ok());
    } else if has(RTF) {
        found.rtf = clipboard.get(named(RTF)).map(|rtf| base64(&trimmed(rtf)));
    } else {
        found.files = clipboard.files();
    }
    found.text = clipboard.text();
    if found.all.is_none() && found.text.is_none() && found.rtf.is_none() {
        found.image = clipboard.image().map(|png| base64(&png));
    }
    found
}

/// A bitmap as a PNG file.
pub fn png(bitmap: HBITMAP) -> Result<Vec<u8>> {
    // SAFETY: all of it lives until the end.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let picture = factory.CreateBitmapFromHBITMAP(bitmap, Default::default(), WICBitmapIgnoreAlpha)?;
        let file = SHCreateMemStream(None).ok_or_else(windows::core::Error::from_thread)?;
        let encoder = factory.CreateEncoder(&GUID_ContainerFormatPng, std::ptr::null())?;
        encoder.Initialize(&file, WICBitmapEncoderNoCache)?;
        let mut frame = None;
        encoder.CreateNewFrame(&mut frame, std::ptr::null_mut())?;
        let frame = frame.expect("a frame");
        frame.Initialize(None)?;
        frame.WriteSource(&picture, std::ptr::null())?;
        frame.Commit()?;
        encoder.Commit()?;
        file.Seek(0, STREAM_SEEK_SET, None)?;
        web::read(&file)
    }
}

/// What the self-test does as another program.
pub mod elsewhere {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use super::*;

    pub fn put(rtf: Option<&[u8]>, text: &str) -> Result<()> {
        let clipboard = Clipboard::open()?;
        // SAFETY: as above.
        unsafe { EmptyClipboard()? };
        if let Some(rtf) = rtf {
            clipboard.put(named(RTF), &[rtf, b"\0"].concat())?;
        }
        clipboard.put_text(text)
    }

    pub fn put_files(files: &[&Path]) -> Result<()> {
        let clipboard = Clipboard::open()?;
        // SAFETY: as above.
        unsafe { EmptyClipboard()? };
        // A DROPFILES: where the names begin, a point, and that they are in UTF-16; and an empty name ends them.
        let head = [20_u32, 0, 0, 0, 1].into_iter().flat_map(u32::to_ne_bytes);
        let names = files.iter().flat_map(|file| file.as_os_str().encode_wide().chain([0])).chain([0]);
        clipboard.put(CF_HDROP.0.into(), &head.chain(names.flat_map(u16::to_ne_bytes)).collect::<Vec<_>>())
    }

    pub fn rtf() -> Option<String> {
        String::from_utf8(trimmed(Clipboard::open().ok()?.get(named(RTF))?)).ok()
    }

    pub fn png() -> Option<Vec<u8>> {
        Clipboard::open().ok()?.get(named(PNG))
    }
}
