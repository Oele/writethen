//! A C interface to WriteThen's core for the native shells (the macOS application first). A
//! shell makes a session on a new or opened document, passes the user's typing, keys and
//! clicks on, draws what [`wt_view_json`] describes and saves with [`wt_save`]. Text
//! measurement comes from the shell, which knows the fonts it draws with: see [`WtMetrics`].
//!
//! Strings are UTF-8 and NUL-terminated. Strings and byte buffers this library returns belong
//! to the caller, who gives them back with [`wt_string_free`] and [`wt_bytes_free`]. The
//! interface is declared in `include/writethen.h`.

mod classic;
mod merge;
mod metrics;
pub use merge::*;
use metrics::ShellMetrics;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_void};
use std::fmt::Write;
use std::sync::{Arc, PoisonError, RwLock};
use writethen_core::arrangement::Arrangement;
use writethen_core::count::Counted;
use writethen_core::document::{Document, Numbering, Paper, Position};
use writethen_core::docx_read::{self, LeftOut, Losses, Wanted};
use writethen_core::find::FindOptions;
use writethen_core::foreign::{self, Use};
use writethen_core::format::{
    Alignment, CharFormat, LineSpacing, SomeRoom, TabKind, Underline, VerticalPosition,
};
use writethen_core::graphic::{Graphic, Handle, HorizontalLine};
use writethen_core::layout::Metrics;
use writethen_core::line_breaks::LineBreaks;
use writethen_core::mac_roman::shown_in;
use writethen_core::macwrite;
use writethen_core::navigate::Selection;
use writethen_core::of_word::copy::{self, Told};
use writethen_core::pict::{self, Layer, Picture};
use writethen_core::place::WindowPlace;
use writethen_core::print::{self, Part};
use writethen_core::region::Region;
use writethen_core::rtf_read::{self, Image};
use writethen_core::ruler::{Change, DragKey};
use writethen_core::screen::Beside;
use writethen_core::session::{Case, Habits, PageSetup, Reads, Session, TableItem, ViewKind};
use writethen_core::spelling::Words;
use writethen_core::text_file::text_of;
use writethen_core::units::Twips;
use writethen_core::view::{GuideKind, Piece, Rect, Spread, View};
use writethen_core::wn_write::ToWrite;
use writethen_core::wn2;
use writethen_core::words::Language;

/// QuickDraw's style bits, as the shell's measuring functions get them.
pub const WT_BOLD: u8 = 1;
pub const WT_ITALIC: u8 = 2;
pub const WT_UNDERLINE: u8 = 4;
pub const WT_OUTLINE: u8 = 8;
pub const WT_SHADOW: u8 = 16;
pub const WT_CONDENSE: u8 = 32;
pub const WT_EXTEND: u8 = 64;

/// The shell's text measurement. `advance` gives the width of one character (a Unicode scalar
/// value) in a font, size and style, in points; `vertical` how far the font reaches above and
/// below the baseline; `cluster_advance` the width, as it is drawn, of what a reader sees as one
/// character though it is several, such as a letter with an accent of its own or an emoji of five (null:
/// `advance`'s of all of them). All get `context` back as their first argument. A session asks for each
/// once, and keeps the answer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WtMetrics {
    pub context: *mut c_void,
    pub advance: WtAdvance,
    pub vertical: extern "C" fn(
        context: *mut c_void,
        font: *const c_char,
        size: u16,
        style: u8,
        ascent: *mut f64,
        descent: *mut f64,
    ),
    pub cluster_advance: Option<WtClusterAdvance>,
}

/// A function that gives a character's width.
pub type WtAdvance =
    extern "C" fn(context: *mut c_void, font: *const c_char, size: u16, style: u8, c: u32) -> f64;

/// The same for a text of several characters that is seen as one.
pub type WtClusterAdvance = extern "C" fn(
    context: *mut c_void,
    font: *const c_char,
    size: u16,
    style: u8,
    text: *const c_char,
) -> f64;

fn style_bits(f: &CharFormat) -> u8 {
    let mut bits = 0;
    for (on, bit) in [
        (f.bold, WT_BOLD),
        (f.italic, WT_ITALIC),
        (f.underline != Underline::None, WT_UNDERLINE),
        (f.outline, WT_OUTLINE),
        (f.shadow, WT_SHADOW),
        (f.condense, WT_CONDENSE),
        (f.extend, WT_EXTEND),
    ] {
        if on {
            bits |= bit;
        }
    }
    bits
}

/// A session: one document being edited, the pictures the shell knows, the document as it was
/// saved last, and what Revert goes back to.
pub struct WtSession(Session<ShellMetrics>, Pictures, Document, Kept);

/// What File ▸ Revert to Saved and Revert to Backup go back to besides the saved document, and what the
/// shell has a copy of.
#[derive(Default)]
struct Kept {
    /// Where the selection was when the document was saved last; None for one never saved, which goes
    /// back to what it began as (B1 never).
    saved: Option<Selection>,
    /// The document as it was saved the time before, and its selection then.
    backup: Option<(Document, Selection)>,
    /// It was brought back without the file it was saved in, so it counts as changed, whatever it holds.
    brought_back: bool,
    /// It was made of a file of another kind, which stays as it was, and has yet to be saved.
    made: bool,
    /// The empty document that a text file's words were put in: what it is a change of in WriteNow's habits (B2).
    empty: Option<Document>,
    /// The document as `wt_copy` gave it last.
    copied: Option<Document>,
    /// The document that is on its way to its file, and its selection (`wt_saving`).
    writing: Option<(Document, Selection)>,
    /// What wt_copy_said tells.
    said: Option<String>,
    /// What of the Word document it is from would be gone if it were saved there, and what the user knows of.
    told: Told,
    /// What the last .docx has no place for of the document.
    of_copy: Losses,
}

impl Kept {
    /// What would be lost with the last .docx as the document's own file, in the place of the one it was opened from
    /// or beside it.
    fn lost(&self, replaces: bool) -> Losses {
        if replaces { self.of_copy.and(self.told[0]) } else { self.of_copy }
    }
}

fn start(session: Session<ShellMetrics>) -> *mut WtSession {
    begin(session, Kept::default())
}

fn begin(session: Session<ShellMetrics>, kept: Kept) -> *mut WtSession {
    let saved = session.document();
    Box::into_raw(Box::new(WtSession(session, Pictures::default(), saved, kept)))
}

/// The pictures the shell was told of, each under its number for as long as the session lives, the one
/// drawn last, and the PNG files the shell gave of them, by their numbers.
#[derive(Default)]
struct Pictures(Vec<Arc<[u8]>>, Option<(usize, Picture)>, HashMap<usize, Arc<[u8]>>);

impl Pictures {
    /// The number of a picture's data, from 1.
    fn id(&mut self, graphic: &Graphic) -> usize {
        let pict = graphic.shared_pict();
        let known = self.0.iter().position(|p| Arc::ptr_eq(p, &pict));
        known.unwrap_or_else(|| {
            self.0.push(pict);
            self.0.len() - 1
        }) + 1
    }

    fn png(&self, graphic: &Graphic) -> Option<Arc<[u8]>> {
        let pict = graphic.shared_pict();
        let id = self.0.iter().position(|p| Arc::ptr_eq(p, &pict))? + 1;
        self.2.get(&id).cloned()
    }
}

/// A new, empty document as WriteNow makes it.
#[unsafe(no_mangle)]
pub extern "C" fn wt_session_new(metrics: WtMetrics) -> *mut WtSession {
    start(Session::new(ShellMetrics::new(metrics)))
}

/// A new, empty document for a region, the two letters of a country: with its paper, and margins of an inch or
/// 2.5 cm.
///
/// # Safety
/// `region` must be a NUL-terminated string, or null for WriteNow's.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_new_for(region: *const c_char, metrics: WtMetrics) -> *mut WtSession {
    start(Session::open(Document::for_region(unsafe { self::region(region) }), ShellMetrics::new(metrics)))
}

/// Whether a region measures in centimetres, for a ruler that nobody has chosen the unit of.
///
/// # Safety
/// `region` must be a NUL-terminated string, or null for WriteNow's.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_region_has_centimetres(region: *const c_char) -> bool {
    unsafe { self::region(region) }.centimetres
}

/// What was typed in a field for a number, with a comma or a full stop as its decimal sign; NaN if it is no number.
///
/// # Safety
/// `text` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_typed_number(text: *const c_char) -> f64 {
    writethen_core::numbers::typed(&unsafe { CStr::from_ptr(text) }.to_string_lossy()).unwrap_or(f64::NAN)
}

unsafe fn region(code: *const c_char) -> Region {
    if code.is_null() {
        return Region::US;
    }
    Region::of(&unsafe { CStr::from_ptr(code) }.to_string_lossy())
}

/// Opens a WriteNow document from its bytes (the data fork), with the window where it was when it was
/// saved: what it shows, the selection and how far it is scrolled. A MacWrite document opens too, at its
/// start. Null if it cannot be read.
///
/// # Safety
/// `data` must point at `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_open(data: *const u8, len: usize, metrics: WtMetrics) -> *mut WtSession {
    if data.is_null() {
        return std::ptr::null_mut();
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let metrics = ShellMetrics::new(metrics);
    if let Some(doc) = macwrite::read(bytes, &metrics) {
        return unsaved(Session::open(doc, metrics));
    }
    let Ok(mut doc) = wn2::read_any(bytes) else { return std::ptr::null_mut() };
    if !wn2::is_old(bytes) {
        let told = copy::take(bytes, &mut doc).unwrap_or_default();
        let at = writethen_core::wn::place(bytes).unwrap_or(WindowPlace::start(&doc.paper));
        let session = Session::open_at(doc, metrics, &at);
        let backup = writethen_core::wn::backup(bytes).map(|(doc, at)| (doc, at.in_main_text()));
        return begin(session, Kept { saved: Some(at.in_main_text()), backup, told, ..Kept::default() });
    }
    let at = wn2::place(bytes, &doc);
    let mut session = Session::open_older(doc, metrics);
    session.go_to(&at);
    unsaved(session)
}

/// A session on what was made of a file of another kind, all of which go through here. Nobody has saved that yet: in
/// WriteNow's habits it counts as changed (O4, RT3 close: WriteNow asks when it is closed at once), in today's not
/// before something is changed in it, as all that it holds is in the file it was made of.
fn unsaved(session: Session<ShellMetrics>) -> *mut WtSession {
    begin(session, Kept { made: true, ..Kept::default() })
}

/// Whether bytes that wt_session_open takes are a document of WriteNow 2.2 or older, or of MacWrite. It opens as a new
/// document then, which has yet to be saved (spec/file-format-2.md, spec/macwrite.md).
///
/// # Safety
/// `data` must point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_is_older(data: *const u8, len: usize) -> bool {
    if data.is_null() {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    wn2::is_old(bytes) || macwrite::is_macwrite(bytes)
}

/// What to say of a file that WriteThen cannot read, as JSON: what it is, and what to do, which may be empty. Null
/// if it holds nothing but text. `to`: 0 it was to be opened, 1 to go into the text, 2 something else.
///
/// # Safety
/// `name` must be a NUL-terminated string and `data` point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_told_of_file(
    name: *const c_char,
    data: *const u8,
    len: usize,
    to: u8,
) -> *mut c_char {
    let bytes = if data.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(data, len) } };
    let name = unsafe { CStr::from_ptr(name) }.to_string_lossy();
    let to = match to {
        0 => Use::Open,
        1 => Use::Insert,
        _ => Use::Other,
    };
    foreign::told(&name, bytes, to).map_or(std::ptr::null_mut(), |(what, more)| {
        into_c(format!("[{},{}]", json_string(&what), json_string(more)))
    })
}

/// The text of a text file, in whichever way its letters were written; null if it holds anything else.
///
/// # Safety
/// `data` must point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_text_of_file(data: *const u8, len: usize) -> *mut c_char {
    let bytes = if data.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(data, len) } };
    text_of(bytes).map_or(std::ptr::null_mut(), into_c)
}

/// A new document made after the default one, from the bytes `wt_default_document` gave; null if they
/// cannot be read.
///
/// # Safety
/// `data` must point at `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_new_from(
    data: *const u8,
    len: usize,
    metrics: WtMetrics,
) -> *mut WtSession {
    unsafe { default_document(data, len) }.map_or(std::ptr::null_mut(), |(doc, at)| {
        start(Session::open_at(doc, ShellMetrics::new(metrics), &at))
    })
}

/// The default document, and where its insertion point is.
unsafe fn default_document(data: *const u8, len: usize) -> Option<(Document, WindowPlace)> {
    if data.is_null() {
        return None;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let doc = writethen_core::wn::read(bytes).ok()?;
    // Only the selection and what is shown: how far the default document was scrolled does not count (DD1).
    let start = WindowPlace::start(&doc.paper);
    let at = writethen_core::wn::place(bytes).map_or(start, |at| WindowPlace {
        selection: at.in_main_text(),
        switches: at.switches,
        ..start
    });
    Some((doc, at))
}

/// Opens a text file, given as UTF-8, as a new document. Each line is a paragraph, or, with
/// `line_breaks` not 0, only an empty line parts paragraphs (WriteNow asks which). It gets a region's paper
/// and margins, as `wt_session_new_for` has it.
///
/// # Safety
/// `text` must be a NUL-terminated string, and `region` one or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_open_text(
    text: *const c_char,
    line_breaks: i32,
    region: *const c_char,
    metrics: WtMetrics,
) -> *mut WtSession {
    let Some(doc) = (unsafe { text_document(text, line_breaks) }) else { return std::ptr::null_mut() };
    let new = Document::for_region(unsafe { self::region(region) });
    let at = WindowPlace::start(&new.paper);
    of_text(new, &at, doc, metrics)
}

/// The same for who has a default document, from the bytes `wt_default_document` gave: the text looks as what
/// one would type in a new document. Null if they cannot be read.
///
/// # Safety
/// `data` must point at `len` readable bytes and `text` be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_open_text_like(
    data: *const u8,
    len: usize,
    text: *const c_char,
    line_breaks: i32,
    metrics: WtMetrics,
) -> *mut WtSession {
    let default = unsafe { default_document(data, len) };
    let Some(((like, at), doc)) = default.zip(unsafe { text_document(text, line_breaks) }) else {
        return std::ptr::null_mut();
    };
    of_text(like, &at, doc, metrics)
}

/// A session on a text file's words, which look as what one would type in the document `like`.
fn of_text(like: Document, at: &WindowPlace, text: Document, metrics: WtMetrics) -> *mut WtSession {
    let filled = |like, text| Session::open_text_like(like, at, text, ShellMetrics::new(metrics));
    let empty = Some(filled(like.clone(), Document::default()).document());
    begin(filled(like, text), Kept { empty, ..Kept::default() })
}

/// Whether the lines of a text file were broken by hand, as JSON: "byHand" true or false, or null where the text does
/// not tell; then "likely" is the likelier, and "samples" has a few of its lines as paragraphs, when each line is one
/// and when only an empty line parts them.
///
/// # Safety
/// `text` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_line_breaks_json(text: *const c_char) -> *mut c_char {
    let LineBreaks { by_hand, likely, samples } =
        LineBreaks::of(&unsafe { CStr::from_ptr(text) }.to_string_lossy());
    let samples = samples.map(|lines| {
        format!("[{}]", lines.iter().map(|line| json_string(line)).collect::<Vec<_>>().join(","))
    });
    into_c(format!(
        r#"{{"byHand":{},"likely":{likely},"samples":[{}]}}"#,
        by_hand.map_or("null".to_owned(), |by_hand| by_hand.to_string()),
        samples.join(",")
    ))
}

unsafe fn text_document(text: *const c_char, line_breaks: i32) -> Option<Document> {
    if text.is_null() {
        return None;
    }
    let text = unsafe { CStr::from_ptr(text) }.to_string_lossy();
    Some(Document::from_text(&text, line_breaks != 0))
}

/// A text with its formats that another program made, on its way into a document: RTF (spec/import.md) or Word's
/// .docx (docs/docx.md).
pub struct WtRichText {
    data: Vec<u8>,
    images: Images,
    /// What was left out when it was read last, and what would be lost if that were the file from then on.
    left_out: LeftOut,
    lost: Losses,
}

/// Its pictures for the shell to decode, and what it made of them.
enum Images {
    Rtf(Vec<Vec<u8>>, Vec<Option<Image>>),
    Docx(Vec<Wanted>, Vec<Option<Graphic>>),
}

impl WtRichText {
    fn new(data: &[u8]) -> Option<WtRichText> {
        let images = if rtf_read::is_rtf(data) {
            let images = rtf_read::images(data);
            let decoded = images.iter().map(|_| None).collect();
            Images::Rtf(images, decoded)
        } else {
            let images = docx_read::images(data).ok()?;
            let decoded = images.iter().map(|_| None).collect();
            Images::Docx(images, decoded)
        };
        Some(WtRichText {
            data: data.to_vec(),
            images,
            left_out: LeftOut::default(),
            lost: Losses::default(),
        })
    }

    fn read(&mut self, metrics: &dyn Metrics) -> Option<Document> {
        match &self.images {
            Images::Rtf(_, decoded) => rtf_read::read(&self.data, decoded, metrics),
            Images::Docx(_, decoded) => {
                let opened = docx_read::read(&self.data, decoded, metrics).ok()?;
                (self.left_out, self.lost) = (opened.left_out, opened.lost);
                Some(opened.document)
            }
        }
    }
}

/// The document of RTF or a .docx without its pictures, for its text or its styles.
fn read_rich_text(data: &[u8], metrics: &dyn Metrics) -> Option<Document> {
    let docx = || docx_read::read(data, &[], metrics).ok().map(|opened| opened.document);
    rtf_read::read(data, &[], metrics).or_else(docx)
}

/// Takes a file or what another program put on the clipboard: null if it is neither RTF nor a .docx that can
/// be read. Free with wt_rich_free.
///
/// # Safety
/// `data` must point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_new(data: *const u8, len: usize) -> *mut WtRichText {
    if data.is_null() {
        return std::ptr::null_mut();
    }
    let made = WtRichText::new(unsafe { std::slice::from_raw_parts(data, len) });
    made.map_or(std::ptr::null_mut(), |rich| Box::into_raw(Box::new(rich)))
}

/// The bytes of its picture `index`, from 0, that the shell is to decode, such as a PNG or JPEG file; null
/// after the last. The shell gives each back with wt_rich_set_image before it uses the text; pictures it does
/// not are left out. The bytes stay the text's.
///
/// # Safety
/// `rich` must be live and `len` valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_image(rich: *const WtRichText, index: usize, len: *mut usize) -> *const u8 {
    let image = unsafe { rich.as_ref() }.and_then(|rich| match &rich.images {
        Images::Rtf(images, _) => images.get(index),
        Images::Docx(images, _) => images.get(index).map(|wanted| &wanted.bytes),
    });
    let Some(image) = image else { return std::ptr::null() };
    unsafe { *len = image.len() };
    image.as_ptr()
}

/// Picture `index` as pixels, as wt_insert_image takes them.
///
/// # Safety
/// `rich` must be live and `rgba` point at 4 × width × height bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_set_image(
    rich: *mut WtRichText,
    index: usize,
    rgba: *const u8,
    width: u32,
    height: u32,
) {
    let Some(rich) = (unsafe { rich.as_mut() }) else { return };
    if rgba.is_null() || !(1..=4000).contains(&width) || !(1..=4000).contains(&height) {
        return;
    }
    let (width, height) = (width as usize, height as usize);
    let rgba = unsafe { std::slice::from_raw_parts(rgba, 4 * width * height) }.to_vec();
    let image = Image { width, height, rgba };
    match &mut rich.images {
        Images::Rtf(_, decoded) => {
            if let Some(place) = decoded.get_mut(index) {
                *place = Some(image);
            }
        }
        Images::Docx(images, decoded) => {
            if let (Some(wanted), Some(place)) = (images.get(index), decoded.get_mut(index)) {
                *place = wanted.graphic(&image);
            }
        }
    }
}

/// Opens it as a new document, which has yet to be saved.
///
/// # Safety
/// `rich` must be live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_open(rich: *mut WtRichText, metrics: WtMetrics) -> *mut WtSession {
    let metrics = ShellMetrics::new(metrics);
    let Some(rich) = (unsafe { rich.as_mut() }) else { return std::ptr::null_mut() };
    let Some(doc) = rich.read(&metrics) else { return std::ptr::null_mut() };
    let told = [rich.lost, Losses::default()];
    begin(Session::open(doc, metrics), Kept { made: true, told, ..Kept::default() })
}

/// Tells that the .docx a session was just opened from is the document's own file, in which it will be saved.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_own_docx(session: *mut WtSession) {
    if let Some(WtSession(s, _, _, kept)) = unsafe { whole(session) } {
        *kept = Kept { saved: Some(s.main_place()), told: kept.told, ..Kept::default() };
    }
}

/// File ▸ Insert Document/Graphic… with it.
///
/// # Safety
/// `rich` must be live and `session` a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_insert(rich: *mut WtRichText, session: *mut WtSession) {
    let (Some(rich), Some(s)) = (unsafe { rich.as_mut() }, unsafe { self::session(session) }) else { return };
    if let Some(doc) = rich.read(s.metrics()) {
        s.insert_document(doc);
    }
}

/// What to tell the user once wt_rich_open or wt_rich_insert has shown it: what of the file is not there; null if
/// there is nothing to tell. Free with wt_string_free.
///
/// # Safety
/// `rich` must be live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_said(rich: *const WtRichText) -> *mut c_char {
    let said = unsafe { rich.as_ref() }.and_then(|rich| rich.left_out.said(language()));
    said.map_or(std::ptr::null_mut(), into_c)
}

/// Gives Paste RTF, as the clipboard of another program had it. `text` is the same without formats, or null:
/// whether that ends with a line end tells whether the last paragraph was copied whole.
///
/// # Safety
/// `rich` must be live, `session` a live session and `text` a NUL-terminated string or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_set_clipboard(
    rich: *const WtRichText,
    session: *mut WtSession,
    text: *const c_char,
) {
    let (Some(rich), Some(s)) = (unsafe { rich.as_ref() }, unsafe { self::session(session) }) else { return };
    let ended = !text.is_null() && {
        let text = unsafe { CStr::from_ptr(text) }.to_bytes();
        matches!(text.last(), Some(b'\n' | b'\r'))
    };
    let Images::Rtf(_, decoded) = &rich.images else { return };
    if let Some(doc) = rtf_read::read_clipping(&rich.data, decoded, s.metrics()) {
        s.set_clipboard_document(doc, ended);
    }
}

/// # Safety
/// `rich` must come from wt_rich_new and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_free(rich: *mut WtRichText) {
    if !rich.is_null() {
        drop(unsafe { Box::from_raw(rich) });
    }
}

/// # Safety
/// `session` must come from one of the functions above and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_session_free(session: *mut WtSession) {
    if !session.is_null() {
        drop(unsafe { Box::from_raw(session) });
    }
}

/// The language of what is shown, the same in every session.
static LANGUAGE: RwLock<Language> = RwLock::new(Language::ENGLISH);

fn language() -> Language {
    *LANGUAGE.read().unwrap_or_else(PoisonError::into_inner)
}

/// Sets the language that WriteThen's own texts are shown in, by its code as the system gives it ("nl",
/// "en-GB"); English where there is no table of it. `mac` is whether to use a Mac's words where others have
/// their own.
///
/// # Safety
/// `code` must be a null-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_language(code: *const c_char, mac: bool) {
    let code = unsafe { text(code) }.unwrap_or_default();
    *LANGUAGE.write().unwrap_or_else(PoisonError::into_inner) = Language::find(code, mac);
}

/// The languages there are, each by its own name: `[{"code":"en","name":"English"},{"code":"nl",…},…]`.
#[unsafe(no_mangle)]
pub extern "C" fn wt_languages_json() -> *mut c_char {
    let all = std::iter::once(("en", "English")).chain(Language::all());
    let all = all.map(|(code, name)| format!(r#"{{"code":"{code}","name":{}}}"#, json_string(name)));
    into_c(format!("[{}]", all.collect::<Vec<_>>().join(",")))
}

/// What an English text of WriteThen's is in the language set, null where that has no other: a text with a
/// name or number filled in is known by the words round it. `context` is for a word that means one thing in
/// one place and another elsewhere (i18n/README.md), "" for none.
///
/// # Safety
/// Both must be null-terminated UTF-8 strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_say(text: *const c_char, context: *const c_char) -> *mut c_char {
    let [Some(text), Some(context)] = [text, context].map(|s| unsafe { self::text(s) }) else {
        return std::ptr::null_mut();
    };
    language().find_text(text, context).map_or(std::ptr::null_mut(), into_c)
}

unsafe fn session<'a>(session: *mut WtSession) -> Option<&'a mut Session<ShellMetrics>> {
    unsafe { whole(session) }.map(|s| &mut s.0)
}

/// A session with what goes with it, in the language set.
unsafe fn whole<'a>(session: *mut WtSession) -> Option<&'a mut WtSession> {
    let there = unsafe { session.as_mut() }?;
    let spoken = language();
    if spoken != there.0.language() {
        shows_now(there, |s| s.speak(spoken));
    }
    Some(there)
}

/// Changes what updating dates and times show. Rows of tables that grow with it are no change of the user's.
fn shows_now(there: &mut WtSession, change: impl FnOnce(&mut Session<ShellMetrics>) -> bool) {
    let was = there.0.document();
    if change(&mut there.0) && was.is_same_but_for_chosen(&there.2) {
        there.2 = there.0.document();
    }
}

unsafe fn text<'a>(s: *const c_char) -> Option<&'a str> {
    if s.is_null() {
        return None;
    }
    unsafe { CStr::from_ptr(s) }.to_str().ok()
}

/// Types text over the selection.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_type(session: *mut WtSession, text: *const c_char) {
    if let (Some(s), Some(t)) = unsafe { (self::session(session), self::text(text)) } {
        s.type_text(t);
    }
}

/// Tells that a dialog opens or another window comes in front: what is typed after it is another step
/// for Undo. `wt_saved` does the same.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_end_typing(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.end_typing();
    }
}

/// Tells that the Tab key is held from now on (after "Tab" through [`wt_key`]), or with 0 that it is
/// let go or the window loses the keyboard. The first character typed while it is held fills that
/// tab's room, a leader, and each further one that of a tab more.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_hold_tab(session: *mut WtSession, held: i32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.tab_held = held != 0;
    }
}

/// A key with its modifiers, named as `harness/m` logs them: "Left", "shift+Right",
/// "BackSpace", "Delete", "Return", "Tab", "alt+z" (⌘Z: `alt` is Command, `super` is
/// Option), or by the core's own name for what today's keys do and WriteNow's do not, such as
/// "word-left" (writethen.h has them all). Returns 0, or -1 for a key the core does not know.
///
/// # Safety
/// `session` must be a live session and `key` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_key(session: *mut WtSession, key: *const c_char) -> i32 {
    match unsafe { (self::session(session), self::text(key)) } {
        (Some(s), Some(k)) => s.key(k).map_or(-1, |()| 0),
        _ => -1,
    }
}

/// A click, `count` in a row, at points from the paper's left edge and from the top of the
/// view, as `wt_view_json` places what it draws.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_click(session: *mut WtSession, x: f64, y: f64, count: u8) {
    if let Some(s) = unsafe { self::session(session) } {
        s.click_view(x, y, count);
    }
}

/// View ▸ Document View (0), Header/Footer View (1) or Footnote View (2).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_show_view(session: *mut WtSession, kind: i32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.show(match kind {
            1 => ViewKind::HeaderFooter,
            2 => ViewKind::Footnotes,
            _ => ViewKind::Document,
        });
    }
}

/// Custom ▸ Paragraph Styles: 0 is New…, which opens the Paragraph Style dialog (its name is
/// typed with wt_type, Return through wt_key is OK, "alt+period" Cancel); another number
/// applies that style.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_paragraph_style(session: *mut WtSession, number: u8) {
    if let Some(s) = unsafe { self::session(session) } {
        if number == 0 { s.new_paragraph_style() } else { s.apply_paragraph_style(number) }
    }
}

/// The styles as JSON: `{"paragraph":[{"number":1,"name":"Body Style","depth":0,
/// "checked":true}, …],"character":[{"number":0,"name":"No Character Style","checked":true},
/// …],"bar":null or {"paragraph":"…","character":"…"},"dialog":null or {"kind":"paragraph" or
/// "character","name":"…","selected":true,"editing":false,"number":0,"fixed":false,"affects":null or [true, …],
/// "key":0,"next":0,"based_on":0,"bases":[1, …],"transparent":false,"marker":false,"definition":["Font =
/// Geneva", …, null, …]},"list":null or {"rows":[{"number":1,"name":"Body Style","depth":0}, null, …],
/// "selected":1,"deletable":false,"definition":[…]}}`. "paragraph" and "character" list the Paragraph and Character Styles
/// submenus after New… and Remove, in their order; "bar" is what the window's style pop-ups
/// show (null: no pop-ups); "dialog" the open style dialog: its name field, whether it edits a
/// style (its name then fixed), its eleven Affects boxes (wt_style_affects; null for a paragraph
/// style based on none, and only the first five for a character style), its pop-ups, whether a
/// character style is transparent, whether it is a footnote style, which has neither key nor
/// base, and its definition in words (null a dotted line; a line that goes on from the one above starts with
/// spaces); "list" the open Edit/Delete Style dialog: its rows (null a dotted
/// line), the selected style and whether Delete works.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_styles_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| into_c(styles_json(s)))
}

fn styles_json(s: &Session<ShellMetrics>) -> String {
    let menu: Vec<String> = s
        .paragraph_styles_menu()
        .iter()
        .map(|(number, name, depth, checked)| {
            let key = s.styles().get(*number).map_or(0, |st| st.key);
            format!(
                r#"{{"number":{number},"name":{},"depth":{depth},"checked":{checked},"key":{}}}"#,
                json_string(name),
                key_json(key)
            )
        })
        .collect();
    let bar = s.style_bar().map_or_else(
        || "null".to_owned(),
        |(p, c)| format!(r#"{{"paragraph":{},"character":{}}}"#, json_string(&p), json_string(&c)),
    );
    let characters: Vec<String> = s
        .character_styles_menu()
        .iter()
        .map(|(number, name, checked)| {
            let key = s.styles().get(*number).map_or(0, |st| st.key);
            format!(
                r#"{{"number":{number},"name":{},"checked":{checked},"key":{}}}"#,
                json_string(name),
                key_json(key)
            )
        })
        .collect();
    let definition = || {
        let lines = s.style_definition();
        let lines: Vec<String> =
            lines.iter().map(|l| l.as_ref().map_or_else(|| "null".to_owned(), |l| json_string(l))).collect();
        lines.join(",")
    };
    let dialog = s.style_dialog.as_ref().map_or_else(
        || "null".to_owned(),
        |d| {
            let kind = match d.kind {
                writethen_core::style::StyleKind::Paragraph => "paragraph",
                writethen_core::style::StyleKind::Character => "character",
            };
            let affects = d.affects.map_or_else(
                || "null".to_owned(),
                |(c, p)| {
                    let boxes = writethen_core::style::affects::CHAR_BOXES
                        .iter()
                        .map(|&bit| c & bit == bit)
                        .chain(writethen_core::style::affects::PARA_BOXES.iter().map(|&bit| p & bit == bit));
                    format!("[{}]", boxes.map(|b| b.to_string()).collect::<Vec<_>>().join(","))
                },
            );
            format!(
                r#"{{"kind":"{kind}","name":{},"selected":{},"editing":{},"number":{},"fixed":{},"affects":{affects},"key":{},"next":{},"based_on":{},"bases":{:?},"transparent":{},"marker":{},"definition":[{}]}}"#,
                json_string(&s.language().style_name(&d.name)),
                d.all,
                d.editing.is_some(),
                d.editing.unwrap_or(0),
                d.fixed_name(),
                d.key,
                d.next,
                d.based_on,
                s.bases_offered(),
                d.transparent,
                s.marker_dialog(),
                definition()
            )
        },
    );
    let list = s.style_list.map_or_else(
        || "null".to_owned(),
        |selected| {
            let depths = s.paragraph_styles_menu();
            let rows: Vec<String> = s
                .style_list_rows()
                .iter()
                .map(|row| match row {
                    None => "null".to_owned(),
                    Some(n) => {
                        let depth = depths.iter().find(|d| d.0 == *n).map_or(0, |d| d.2);
                        let name = json_string(&s.style_name(*n));
                        format!(r#"{{"number":{n},"name":{name},"depth":{depth}}}"#)
                    }
                })
                .collect();
            format!(
                r#"{{"rows":[{}],"selected":{selected},"deletable":{},"definition":[{}]}}"#,
                rows.join(","),
                s.listed_style_deletable(),
                definition()
            )
        },
    );
    format!(
        r#"{{"paragraph":[{}],"character":[{}],"bar":{bar},"dialog":{dialog},"list":{list}}}"#,
        menu.join(","),
        characters.join(",")
    )
}

/// Custom ▸ Edit/Delete Style… (⇧⌘E): opens its dialog, listed in wt_styles_json's "list".
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_edit_delete_style(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.edit_delete_style();
    }
}

/// The Edit/Delete Style dialog: 0 selects style `number` in the list, 1 is Delete, 2 Edit…
/// (which opens the style's own dialog), 3 Cancel. Without it, 4 opens the dialog of style `number`,
/// as choosing it in the menu with Option does.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_list(session: *mut WtSession, action: i32, number: u8) {
    if let Some(s) = unsafe { self::session(session) } {
        match action {
            0 => s.select_listed_style(number),
            1 => s.delete_listed_style(),
            2 => s.edit_listed_style(),
            3 => s.cancel_style_list(),
            4 => s.open_style(number),
            _ => {}
        }
    }
}

/// A style key as JSON: null for none, else {"key":byte,"label":"⌘5"}.
fn key_json(key: u8) -> String {
    if key == 0 {
        return "null".to_owned();
    }
    format!(r#"{{"key":{key},"label":{}}}"#, json_string(&writethen_core::style::key_label(key)))
}

/// The ⌘ Key pop-up's items as JSON, for the style dialogs: [{"key":0,"label":"None"}, null
/// (a line), {"key":53,"label":"⌘5"}, …], with "taken":true where another style has the key, and
/// in today's habits "from":"Save As" where a style takes it from a command.
/// Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_keys_json(session: *mut WtSession) -> *mut c_char {
    let session = unsafe { self::session(session) };
    let today = session.as_ref().is_some_and(|s| s.habits() == Habits::Today);
    let taken = session.map(|s| s.taken_keys()).unwrap_or_default();
    let items: Vec<String> = writethen_core::style::KEYS
        .iter()
        .map(|k| match k {
            None => "null".to_owned(),
            Some(k) => {
                let label = json_string(&writethen_core::style::key_label(*k));
                let taken = if taken.contains(k) { r#","taken":true"# } else { "" };
                let from = writethen_core::style::key_of_today(*k).filter(|_| today);
                let from = from.map(|f| format!(r#","from":{}"#, json_string(f))).unwrap_or_default();
                format!(r#"{{"key":{k},"label":{label}{taken}{from}}}"#)
            }
        })
        .collect();
    into_c(format!("[{}]", items.join(",")))
}

/// The open style dialog's pop-ups: `key` a byte from wt_style_keys_json (⌘ Key), `next` a
/// paragraph style's number or 0 for This Style (Next paragraph use), `base` a style's number
/// or 0 for None (Base this style on; the dialog's "bases" in wt_styles_json are those it offers);
/// -1 leaves one as it is.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_dialog_choose(session: *mut WtSession, key: i32, next: i32, base: i32) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    let taken = s.taken_keys();
    let Some(d) = s.style_dialog.as_mut() else { return };
    if let Some(k) = u8::try_from(key).ok().filter(|k| !taken.contains(k)) {
        d.key = k;
    }
    if let Ok(n) = u8::try_from(next) {
        s.choose_next(n);
    }
    if let Ok(b) = u8::try_from(base) {
        s.choose_base(b);
    }
}

/// The name in a style's dialog, instead of typing it with wt_type; WriteNow's own styles keep theirs. A name
/// that WriteThen gave is English in the document, whatever the language.
///
/// # Safety
/// `session` must be a live session; `name` must be a null-terminated UTF-8 string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_dialog_name(session: *mut WtSession, name: *const c_char) {
    if let (Some(s), Some(name)) = (unsafe { self::session(session) }, unsafe { self::text(name) }) {
        s.name_style(&s.language().style_named(name));
    }
}

/// Opaque (false) or Transparent (true), the first items of the Style menu while the Character
/// Style dialog is open: whether text in the style keeps the styles it has besides.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_transparent(session: *mut WtSession, transparent: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        s.set_transparent(transparent);
    }
}

/// Custom ▸ Add to Style (⇧⌘Z, also through wt_key).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_add_to_style(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.add_to_style();
    }
}

/// Remove in Custom ▸ Paragraph Styles (`character` false) or Character Styles (true).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_remove(session: *mut WtSession, character: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        if character {
            s.remove_character_changes();
        } else {
            s.remove_paragraph_changes();
        }
    }
}

/// Custom ▸ Import Styles… from the WriteNow, MacWrite or Word document or RTF file in `data`: false if it
/// cannot be read.
///
/// # Safety
/// `session` must be a live session; `data` must point to `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_import_styles(session: *mut WtSession, data: *const u8, len: usize) -> bool {
    let Some(s) = (unsafe { self::session(session) }) else { return false };
    if data.is_null() {
        return false;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let read = read_rich_text(bytes, s.metrics())
        .or_else(|| macwrite::read(bytes, s.metrics()))
        .or_else(|| writethen_core::wn::read(bytes).ok());
    let Some(doc) = read else { return false };
    s.import_styles(&doc.styles);
    true
}

/// An Affects box clicked in the style dialog: 0 to 4 Font, Size,
/// Style, Color, Super/Sub; 5 to 10 Left Margin, First Line Indent, Right Margin, Alignment,
/// Line Spacing, Tabs.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style_affects(session: *mut WtSession, index: i32) {
    if let (Some(s), Ok(index)) = (unsafe { self::session(session) }, usize::try_from(index)) {
        s.toggle_affects(index);
    }
}

/// Custom ▸ Character Styles: -1 is New…, which opens the Character Style dialog (as for
/// wt_paragraph_style), 0 is No Character Style, another number applies that style.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_character_style(session: *mut WtSession, number: i32) {
    if let Some(s) = unsafe { self::session(session) } {
        match u8::try_from(number) {
            Ok(n) => s.apply_character_style(n),
            Err(_) if number < 0 => s.new_character_style(),
            Err(_) => {}
        }
    }
}

/// Shift-click, or the mouse moving while a button is down.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_extend(session: *mut WtSession, x: f64, y: f64) {
    if let Some(s) = unsafe { self::session(session) } {
        s.extend_view(x, y);
    }
}

/// Where a picture that is dragged over the view would go into the text, as wt_view_json has its "caret"; null on
/// a header, footer or footnote of the pages, where a click does nothing either. Nothing changes.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insertion_json(session: *mut WtSession, x: f64, y: f64) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        into_c(s.insertion_at(x, y).as_ref().map_or_else(|| "null".to_owned(), rect_json))
    })
}

/// It is let go there: the insertion point goes where wt_insertion_json says, for what is inserted next.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_drop_at(session: *mut WtSession, x: f64, y: f64) {
    if let Some(s) = unsafe { self::session(session) } {
        s.drop_at(x, y);
    }
}

/// A right click, before its menu opens, which WriteNow does not have: what is selected there stays selected, a
/// picture is chosen, and elsewhere the insertion point goes there. Returns 0, or 1 on a header, 2 on a footer
/// and 3 on a footnote of the pages, where nothing moves and `wt_click` with two clicks opens it in its view.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_point_at(session: *mut WtSession, x: f64, y: f64) -> i32 {
    match unsafe { self::session(session) }.and_then(|s| s.point_at(x, y)) {
        None => 0,
        Some(Beside::Header(_)) => 1,
        Some(Beside::Footer(_)) => 2,
        Some(Beside::Note(_)) => 3,
    }
}

/// For that menu: the first guesses for the word with the insertion point, ["quick",…], none if it is right or
/// if there are no words yet (`wt_set_words`).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_guesses_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let guesses: Vec<String> = s.guesses_here().iter().map(|g| json_string(g)).collect();
        into_c(format!("[{}]", guesses.join(",")))
    })
}

/// One of them takes the word's place.
///
/// # Safety
/// `session` must be a live session and `guess` a C string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_put_guess(session: *mut WtSession, guess: *const c_char) {
    if let (Some(s), false) = (unsafe { self::session(session) }, guess.is_null()) {
        s.put_guess(&unsafe { CStr::from_ptr(guess) }.to_string_lossy());
    }
}

/// Gives the chosen picture the size it had when it was put in, and shows all of it. Returns whether that
/// changes it; with `query` it only tells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_original_size(session: *mut WtSession, query: i32) -> bool {
    unsafe { self::session(session) }.is_some_and(|s| {
        let changes = s.is_resized();
        if query == 0 {
            s.original_size();
        }
        changes
    })
}

/// The mouse button goes up after `wt_click` and the `wt_extend`s of a drag.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_release(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.release();
    }
}

/// Font ▸ a font, by name, on the selection or for the text typed next.
///
/// # Safety
/// `session` must be a live session and `name` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_font(session: *mut WtSession, name: *const c_char) {
    if let (Some(s), Some(n)) = unsafe { (self::session(session), self::text(name)) } {
        s.font(n);
    }
}

/// Size ▸ a size in points.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_size(session: *mut WtSession, points: u16) {
    if let Some(s) = unsafe { self::session(session) } {
        s.size(points);
    }
}

/// Style ▸ an item: 0 Plain Text, 1 Bold, 2 Italic, 3 Underline (single), 4 Outline,
/// 5 Shadow, 6 Condense, 7 Extend, 8 Strike Thru, 9 Superscript, 10 Subscript, 11 None (neither); 20 to 26 the
/// Underline submenu's Single, Double, Thick, Gray, Charcoal, Dashed, Dotted. Returns 0, or
/// -1 for an unknown item.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_style(session: *mut WtSession, item: i32) -> i32 {
    use writethen_core::session::StyleCommand as S;
    let Some(s) = (unsafe { self::session(session) }) else { return -1 };
    let kinds = [
        Underline::Single,
        Underline::Double,
        Underline::Thick,
        Underline::Gray,
        Underline::Charcoal,
        Underline::Dashed,
        Underline::Dotted,
    ];
    let command = match item {
        0 => S::Plain,
        1 => S::Bold,
        2 => S::Italic,
        3 => S::Underline,
        4 => S::Outline,
        5 => S::Shadow,
        6 => S::Condense,
        7 => S::Extend,
        8 => S::Strike,
        9 => S::Superscript,
        10 => S::Subscript,
        11 => S::NoScript,
        20..=26 => S::UnderlineAs(kinds[(item - 20) as usize]),
        _ => return -1,
    };
    s.style(command);
    0
}

/// What the menus' check marks and the ruler show, as JSON; free with wt_string_free:
/// `{"font":"Geneva","size":12,"style":0,"underline":0,"strike":false,"vertical":0,
/// "color":[0,0,0],"ruler":{"origin":0,"width":612,"left":72,"first":72,"right":540,
/// "alignment":0,"spacing":16,"fixed":false,"number":72,"ticks":8,"step":4.5,
/// "tabs":[{"at":108,"kind":0},…]}}`, the first
/// selected character's format (`style`, `underline` and `vertical` as in wt_view_json) and the
/// first selected paragraph's ruler. Positions are points from `origin`, the ruler's 0 in the
/// view; alignment is 0 left, 1 justified, 2 centred, 3 right, as the ruler's buttons are; a
/// tab's kind 0 left, 1 centre, 2 right, 3 decimal, as its wells are. The scale has a number every
/// `number` points, with `ticks` ticks from one to the next, each at the whole point below its
/// place; what is dragged goes to the nearest `step` and then to the whole point below.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_format_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let (f, r) = (s.current_format(), s.shown_ruler());
        let ((origin, width), scale) = (s.ruler_place(), s.ruler_scale());
        let (spacing, fixed) = match r.line_spacing {
            LineSpacing::Fixed(t) => (t, true),
            LineSpacing::Flexible(t) => (t, false),
        };
        let tabs: Vec<String> = r
            .tabs
            .iter()
            .map(|t| {
                let kind = TAB_KINDS.iter().position(|&k| k == t.kind).unwrap_or(0);
                format!(r#"{{"at":{},"kind":{kind}}}"#, t.position.as_points())
            })
            .collect();
        into_c(format!(
            r#"{{"font":{},"size":{},"style":{},"underline":{},"strike":{},"vertical":{},"color":[{},{},{}],"ruler":{{"origin":{origin},"width":{width},"left":{},"first":{},"right":{},"alignment":{},"spacing":{},"fixed":{fixed},"number":{},"ticks":{},"step":{},"tabs":[{}]}}}}"#,
            json_string(&f.font),
            f.size,
            style_bits(&f),
            f.underline as u8,
            f.strike,
            vertical_number(f.vertical),
            f.color.red,
            f.color.green,
            f.color.blue,
            r.left_margin.as_points(),
            r.first_line.as_points(),
            width - r.right_margin.as_points(),
            ALIGNMENTS.iter().position(|&a| a == r.alignment).unwrap_or(0),
            spacing.as_points(),
            scale.number(),
            scale.ticks(),
            scale.step(),
            tabs.join(",")
        ))
    })
}

/// The ruler's alignment buttons, from the left.
const ALIGNMENTS: [Alignment; 4] = [Alignment::Left, Alignment::Justify, Alignment::Center, Alignment::Right];

/// The ruler's tab wells, from the left.
const TAB_KINDS: [TabKind; 4] = [TabKind::Left, TabKind::Center, TabKind::Right, TabKind::Decimal];

/// How many points up superscript is moved; negative for subscript.
fn vertical_number(v: VerticalPosition) -> i16 {
    v.shift()
}

fn twips(points: f64) -> Twips {
    Twips((points * 20.0).round() as i32)
}

/// The key held while the ruler is changed: 1 Shift, 2 Command, else none.
fn drag_key(key: u32) -> DragKey {
    [DragKey::None, DragKey::Shift, DragKey::Command][if key > 2 { 0 } else { key as usize }]
}

/// The ruler's alignment buttons: 0 left, 1 justified, 2 centred, 3 right. `key` as in
/// wt_ruler_marker.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_align(session: *mut WtSession, alignment: u32, key: u32) {
    if let (Some(s), Some(&a)) = (unsafe { self::session(session) }, ALIGNMENTS.get(alignment as usize)) {
        s.change_ruler(Change::Align(a), drag_key(key));
    }
}

/// Drops a margin's marker at `to` (points as in wt_format_json): `marker` 0 for the left
/// margin, which takes the first line's mark along, 1 for the first line, 2 for the right margin.
/// With several paragraphs selected each gets the place it is dropped at; with `key` 1, Shift held,
/// only those whose ruler is as the first one's change, and with 2, Command, each moves by the
/// same distance.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_marker(session: *mut WtSession, marker: u32, to: f64, key: u32) {
    use writethen_core::ruler::Marker;
    if let Some(s) = unsafe { self::session(session) } {
        let (marker, to) = match marker {
            0 => (Marker::LeftMargin, to),
            1 => (Marker::FirstLine, to),
            _ => (Marker::RightMargin, s.ruler_place().1 - to),
        };
        s.change_ruler(Change::Margin(marker, twips(to)), drag_key(key));
    }
}

/// A tab dragged on the ruler from `from` to `to`: a negative `from` takes a new one of `kind`
/// out of its well, a negative `to` drops it off the ruler, which removes it. The other selected
/// paragraphs get all the first one's tabs; `key` as in wt_ruler_marker.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_tab(session: *mut WtSession, from: f64, to: f64, kind: u32, key: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        let kind = TAB_KINDS[kind.min(3) as usize];
        let place = |points: f64| (points >= 0.0).then(|| twips(points));
        s.change_ruler(Change::Tab { from: place(from), to: place(to), kind }, drag_key(key));
    }
}

/// The ruler's line spacing in points; `key` as in wt_ruler_marker. The kind stays.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_spacing(session: *mut WtSession, points: f64, key: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.change_ruler(Change::Space(twips(points.clamp(1.0, 127.0))), drag_key(key));
    }
}

/// The ruler's buttons for a point less (`by` -1) or more (1) line spacing; `key` as in
/// wt_ruler_marker. WriteNow's go on while held, after half a second, five points a second: for
/// those `going_on` is true, which makes them one step for Undo.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_space_by(session: *mut WtSession, by: i32, key: u32, going_on: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        s.space_by(Twips::points(by.clamp(-127, 127)), drag_key(key), going_on);
    }
}

/// The ruler's Fixed or Flexible line spacing; `key` as in wt_ruler_marker. The value stays.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_ruler_fixed(session: *mut WtSession, fixed: bool, key: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.change_ruler(Change::Fixed(fixed), drag_key(key));
    }
}

/// The space above and below the selected paragraphs, WriteThen's own, as JSON; free with wt_string_free:
/// `{"above":8,"below":null,"none":false}`, in points, `none` that there is none between paragraphs of the
/// same style, and null for what differs between them. While a paragraph style's dialog is open it is the
/// style's.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_paragraph_space_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let room = s.shown_room();
        let or_null = |value: Option<String>| value.unwrap_or("null".to_owned());
        let points = |room: Option<Twips>| or_null(room.map(|t| t.as_points().to_string()));
        into_c(format!(
            r#"{{"above":{},"below":{},"none":{}}}"#,
            points(room.above),
            points(room.below),
            or_null(room.none_between.map(|none| none.to_string()))
        ))
    })
}

/// Another space above and below the selected paragraphs, in points, and whether there is none between
/// those of the same style (0 or 1). What is negative stays as it is with each of them.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_paragraph_space(session: *mut WtSession, above: f64, below: f64, none: i32) {
    let some = |points: f64| (points >= 0.0).then(|| twips(points));
    let room =
        SomeRoom { above: some(above), below: some(below), none_between: (none >= 0).then_some(none > 0) };
    if let Some(s) = unsafe { self::session(session) }
        && room != SomeRoom::default()
    {
        s.change_ruler(Change::Room(room), DragKey::None);
    }
}

/// What the Color palette shows, of the text or, with `cells`, of the chosen cells (tool 8), as JSON;
/// free with wt_string_free: its colours, a row of eight after the other, and the present one with its
/// name, which need not be one of them:
/// `{"colors":[{"color":[0,0,0],"name":"Black"},…],"now":{"color":[0,0,0],"name":"Black"}}`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_palette_json(session: *mut WtSession, cells: bool) -> *mut c_char {
    let Some(s) = (unsafe { self::session(session) }) else { return std::ptr::null_mut() };
    let told = |c: writethen_core::format::Rgb| {
        let name = json_string(&s.language().say(&writethen_core::definition::color_name(c), "colour"));
        format!(r#"{{"color":[{},{},{}],"name":{name}}}"#, c.red, c.green, c.blue)
    };
    let all = (0..11)
        .flat_map(|row| (0..8).filter_map(move |column| writethen_core::session::palette(row, column)));
    let now = if cells { s.cells_fill() } else { None }.unwrap_or_else(|| s.current_format().color);
    into_c(format!(r#"{{"colors":[{}],"now":{}}}"#, all.map(told).collect::<Vec<_>>().join(","), told(now)))
}

/// Style ▸ Color: a colour, 16 bits per component (wt_palette_json has the palette's).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_color(session: *mut WtSession, red: u16, green: u16, blue: u16) {
    if let Some(s) = unsafe { self::session(session) } {
        s.style(writethen_core::session::StyleCommand::Color(writethen_core::format::Rgb {
            red,
            green,
            blue,
        }));
    }
}

fn into_c(s: String) -> *mut c_char {
    // All pages for printing are long: they stay where they are.
    let mut bytes = s.into_bytes();
    bytes.retain(|&byte| byte != 0);
    CString::new(bytes).unwrap_or_default().into_raw()
}

/// Edit ▸ Clear: deletes the selection, or empties the chosen cells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_clear(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.clear();
    }
}

/// Edit ▸ Count…, what its dialog shows: {"of", "words", "characters", "paragraphs"} and, as text
/// ("4.33", "n/a"), "characters_per_word" and "words_per_paragraph". `of` is what was counted:
/// "selection" or, without one, what the view shows: "document", "headers" or "footnotes".
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_count_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let c = s.count();
        into_c(format!(
            r#"{{"of":"{}","words":{},"characters":{},"paragraphs":{},"characters_per_word":"{}","words_per_paragraph":"{}"}}"#,
            match c.of {
                Counted::Document => "document",
                Counted::HeadersAndFooters => "headers",
                Counted::Footnotes => "footnotes",
                Counted::Selection => "selection",
            },
            c.words,
            c.characters,
            c.paragraphs,
            c.characters_per_word(),
            c.words_per_paragraph()
        ))
    })
}

/// A word list for Check Spelling, which sessions can share.
pub struct WtWords(Arc<Words>);

/// Reads a word list: UTF-8 text with a word on each line, in any order (words/english.txt), or with the
/// marks of words/dutch.txt.
///
/// # Safety
/// `list` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_words_new(list: *const c_char) -> *mut WtWords {
    if list.is_null() {
        return std::ptr::null_mut();
    }
    let list = unsafe { CStr::from_ptr(list) }.to_string_lossy();
    Box::into_raw(Box::new(WtWords(Arc::new(Words::parse(&list)))))
}

/// How many words a text of the user's has as such a list, which wt_words_new then reads after the
/// others; 0 if it is something else.
///
/// # Safety
/// `list` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_words_count(list: *const c_char) -> usize {
    if list.is_null() { 0 } else { Words::count(&unsafe { CStr::from_ptr(list) }.to_string_lossy()) }
}

/// The sessions that got the list keep it.
///
/// # Safety
/// `words` must come from `wt_words_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_words_free(words: *mut WtWords) {
    if !words.is_null() {
        drop(unsafe { Box::from_raw(words) });
    }
}

/// Gives a session the words Check Spelling knows, in the place of all that it had.
///
/// # Safety
/// `session` must be a live session and `words` come from `wt_words_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_words(session: *mut WtSession, words: *const WtWords) {
    if let (Some(s), Some(words)) = unsafe { (self::session(session), words.as_ref()) } {
        s.set_words(words.0.clone());
    }
}

/// Another language's words beside those: each paragraph goes by the list that knows more of its words, where they do
/// not tell by that of the paragraph before, and at the start of a document by the first.
///
/// # Safety
/// `session` must be a live session and `words` come from `wt_words_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_add_words(session: *mut WtSession, words: *const WtWords) {
    if let (Some(s), Some(words)) = unsafe { (self::session(session), words.as_ref()) } {
        s.add_words(words.0.clone());
    }
}

/// 1 if the paragraph with the insertion point, or with `anywhere` one of the document, is in none of the languages
/// that the session has the words of: then another list may help.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_in_another_language(session: *mut WtSession, anywhere: bool) -> i32 {
    unsafe { self::session(session) }.map_or(0, |s| s.is_in_another_language(anywhere).into())
}

/// What Learn and Forget have done, a word on each line, for the shell to keep and give to its other
/// documents with wt_set_learned_words: words that count as right and, with a hyphen before them, wrong.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_learned_words(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }
        .map_or(std::ptr::null_mut(), |s| into_c(s.learned_words().map(|w| format!("{w}\n")).collect()))
}

/// # Safety
/// `session` must be a live session and `words` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_learned_words(session: *mut WtSession, words: *const c_char) {
    if let (Some(s), false) = (unsafe { self::session(session) }, words.is_null()) {
        s.set_learned_words(unsafe { CStr::from_ptr(words) }.to_string_lossy().lines());
    }
}

/// The Check Spelling window (Edit ▸ Check Spelling…): 0 opens it, 1 is Check, 2 Ignore, 3 Learn,
/// 4 Forget, 5 its check box Check after replace, 6 closes it, 7 looks up again what is selected.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_spelling(session: *mut WtSession, action: i32) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    match action {
        0 => s.open_spelling(),
        1 => s.check_spelling(),
        2 => s.ignore_word(),
        3 => s.learn_word(),
        4 => s.forget_word(),
        5 => s.spelling.check_after_replace = !s.spelling.check_after_replace,
        6 => s.close_spelling(),
        7 => s.look_up_again(),
        _ => {}
    }
}

/// A guess's button in it, counted from 0.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_use_guess(session: *mut WtSession, index: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.use_guess(index as usize);
    }
}

/// What it shows: {"open","next","check_after_replace","guesses":["quick",…],"dimmed","message"}. "dimmed"
/// is how many of the guesses are, from the first; the message stands in their place. "next" tells that
/// opening it goes on checking, so that the menu item is Check Next.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_spelling_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let w = &s.spelling;
        let guesses: Vec<String> = w.guesses.iter().map(|g| json_string(g)).collect();
        into_c(format!(
            r#"{{"open":{},"next":{},"began":{},"check_after_replace":{},"guesses":[{}],"dimmed":{},"message":{}}}"#,
            w.open,
            s.checks_next(),
            s.check_began(),
            w.check_after_replace,
            guesses.join(","),
            w.dimmed,
            json_string(w.message)
        ))
    })
}

/// The titles of the menu items that are dimmed as things are, ["Cut",…], by WriteNow's names; their
/// keys do nothing either. Undo and Revert to Saved have calls of their own.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_dimmed_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let items: Vec<String> = s.dimmed().into_iter().map(json_string).collect();
        into_c(format!("[{}]", items.join(",")))
    })
}

/// What the first item of the Edit menu says: "Undo Typing", "Redo Cut", "Can't Undo"…
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_undo_item(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| into_c(s.undo_item()))
}

/// The habits of today, with many steps to undo and to redo, or WriteNow's, which a session has at first
/// (docs/deviations.md). It can be changed at any time; the document stays as it is, and of the steps only
/// the last one is left.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_habits(session: *mut WtSession, today: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        s.set_habits(if today { Habits::Today } else { Habits::WriteNow });
    }
}

/// What a second item says in today's habits: "Redo Typing" or "Redo" alone; always "Can't Redo" in WriteNow's.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_redo_item(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| into_c(s.redo_item()))
}

/// Takes back the step that wt_undo_item names, as the key "alt+z" does; in WriteNow's habits it is done
/// again the next time.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_undo(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.undo();
    }
}

/// Does the step again that wt_redo_item names.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_redo(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.redo();
    }
}

/// The view as JSON: `{"lines":[{"top":…,"height":…,"baseline":…,"pieces":[{"x":…,
/// "text":"…","font":"Geneva","size":12,"style":0,"color":[0,0,0],"vertical":0,"underline":0,
/// "strike":false}]}],"highlight":[{"x":…,"y":…,"width":…,"height":…}],"caret":{…} or null,
/// "pages":[{"x":0,"y":…,"width":…,"height":…}],"scroll":…}`, with "view", "decorations",
/// "rules", "guides", "bars" and "alert" as writethen.h says. `style` holds the WT_ bits;
/// `vertical` is how many points up the text is, negative for down; `underline` is 0 for none, 1 to 7 for the Underline submenu's items; colours are 16-bit RGB. Positions are
/// points in the page view: pages as large as the paper, one below the other with a grey
/// band of 10 between them; `scroll` is how far down the window shows it. Of all but the pages there is what
/// the pages in the window have ([`Session::window_view`]). A tab's leader is a piece
/// for each time it stands, its `width` the step to the next. A piece has "words" where its text is not laid
/// out as wide as it is drawn (writethen.h).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_view_json(session: *mut WtSession) -> *mut c_char {
    unsafe { whole(session) }.map_or(std::ptr::null_mut(), |WtSession(s, pictures, ..)| {
        let kind = match s.view_kind {
            ViewKind::Document => "document",
            ViewKind::HeaderFooter => "headerfooter",
            ViewKind::Footnotes => "footnotes",
        };
        into_c(view_json(&s.window_view(), s.scroll, kind, s.alert.as_deref(), s.palette_shown(), pictures))
    })
}

/// View ▸ Show Markers / Hide Markers (⌘Y, also through wt_key): returns whether markers now
/// show. With `query` nonzero it only tells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_markers(session: *mut WtSession, query: i32) -> bool {
    unsafe { self::session(session) }.is_some_and(|s| {
        if query == 0 {
            s.toggle_markers();
        }
        s.show_markers
    })
}

/// View ▸ Show Invisibles / Hide Invisibles (⌘;, also through wt_key): returns whether they
/// now show. With `query` nonzero it only tells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_invisibles(session: *mut WtSession, query: i32) -> bool {
    unsafe { self::session(session) }.is_some_and(|s| {
        if query == 0 {
            s.show_invisibles = !s.show_invisibles;
        }
        s.show_invisibles
    })
}

/// The Find/Replace window (⌘F): sets its fields and check boxes and does what a button does.
/// `find` and `replace` are the fields' texts, null to leave one as it was; `options` has 1 for
/// Find Backward, 2 for Wrap Around, 4 for Whole Word and 8 for Match Case, or is negative to leave
/// them; `action` is 0 for nothing, 1 for Find (and Find Again, ⌘G), 2 for Replace, 3 for Replace,
/// then Find, 4 for Replace All. What there is to say ("Text not found.") comes as the view's
/// "alert".
///
/// # Safety
/// `session` must be a live session; `find` and `replace` null or strings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_find(
    session: *mut WtSession,
    find: *const c_char,
    replace: *const c_char,
    options: i32,
    action: i32,
) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    for (text, field) in [(find, &mut s.find.find_text), (replace, &mut s.find.replace_text)] {
        if !text.is_null() {
            *field = unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned();
        }
    }
    if options >= 0 {
        s.find.options = FindOptions {
            backward: options & 1 != 0,
            wrap_around: options & 2 != 0,
            whole_word: options & 4 != 0,
            match_case: options & 8 != 0,
        };
    }
    match action {
        1 => s.find_next(),
        2 => s.replace(),
        3 => {
            s.replace();
            s.find_next();
        }
        4 => s.replace_all(),
        _ => {}
    }
}

/// The Find/Replace window's state as JSON: {"find":"…","replace":"…","options":0}, the options as
/// in wt_find. Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_find_json(session: *mut WtSession) -> *mut c_char {
    let Some(s) = (unsafe { self::session(session) }) else { return std::ptr::null_mut() };
    let o = &s.find.options;
    let options = [o.backward, o.wrap_around, o.whole_word, o.match_case]
        .iter()
        .enumerate()
        .map(|(i, &on)| u32::from(on) << i)
        .sum::<u32>();
    into_c(format!(
        r#"{{"find":{},"replace":{},"options":{options}}}"#,
        json_string(&s.find.find_text),
        json_string(&s.find.replace_text)
    ))
}

/// Edit ▸ Change Case… for the selected text: 0 Capitalize Words, 1 Lowercase, 2 Uppercase (the
/// dialog's default button).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_change_case(session: *mut WtSession, choice: i32) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    match choice {
        0 => s.change_case(Case::Capitalize),
        1 => s.change_case(Case::Lower),
        2 => s.change_case(Case::Upper),
        _ => {}
    }
}

/// View ▸ Go to Page…: scrolls to the top of the page with that number, as pages are numbered on paper.
/// With 0 it stays and gives the number the dialog proposes, that of the next page.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_go_to_page(session: *mut WtSession, page: u32) -> u32 {
    let Some(s) = (unsafe { self::session(session) }) else { return 0 };
    if page > 0 {
        s.go_to_page(page as usize);
    }
    s.next_page() as u32
}

/// Print Preview's third tool: scrolls to the top of a page, counted from 0, whatever its number.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_show_page(session: *mut WtSession, page: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.show_page(page as usize);
    }
}

/// View ▸ Go to Selection: scrolls to the insertion point or the start of the selection.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_go_to_selection(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.go_to_selection();
    }
}

/// File ▸ Page Setup's settings. Lengths are in points; numbers that are only on or off are 0
/// or 1.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WtPageSetup {
    /// The paper as it lies in the printer: wider than high for landscape.
    pub paper_width: f64,
    pub paper_height: f64,
    /// Header and footer heights. They only change while `fixed_bands` is 1.
    pub header: f64,
    pub footer: f64,
    pub binding_left: f64,
    pub binding_right: f64,
    /// Page Wrap Factor, 6 to 64.
    pub wrap: f64,
    /// Reduce or Enlarge, in percent.
    pub scale: u32,
    pub columns: u32,
    pub first_page: u32,
    pub first_note: u32,
    /// Auto-Number Footnotes.
    pub auto_notes: u32,
    /// Set Header/Footer Height.
    pub fixed_bands: u32,
    /// The binding margins' Alternate.
    pub alternate: u32,
    pub fractional: u32,
    /// Ruler Reduction, in percent.
    pub ruler: u32,
}

/// Puts the document's page settings in `out`.
///
/// # Safety
/// `session` must be a live session, `out` writable or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_page_setup(session: *mut WtSession, out: *mut WtPageSetup) {
    let (Some(s), Some(out)) = (unsafe { self::session(session) }, unsafe { out.as_mut() }) else { return };
    let PageSetup { paper: p, numbering: n } = s.page_setup();
    let scale = f64::from(p.scale) / 100.0;
    *out = WtPageSetup {
        paper_width: (p.full_width().as_points() * scale).round(),
        paper_height: (p.height.as_points() * scale).round(),
        header: p.header.as_points(),
        footer: p.footer.as_points(),
        binding_left: p.binding[0].as_points(),
        binding_right: p.binding[1].as_points(),
        wrap: p.wrap.as_points(),
        scale: p.scale.into(),
        columns: p.columns.into(),
        first_page: n.first_page.into(),
        first_note: n.first_note.into(),
        auto_notes: n.auto_notes.into(),
        fixed_bands: p.fixed_bands.into(),
        alternate: p.alternate.into(),
        fractional: p.fractional.into(),
        ruler: p.ruler.into(),
    };
}

/// OK in File ▸ Page Setup: 0, or -1 if a setting cannot be (nothing then changes). A narrower
/// column brings the view's "alert". Another Ruler Reduction, 25 to 400, takes all
/// rulers along.
///
/// # Safety
/// `session` must be a live session, `setup` point at settings.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_page_setup(session: *mut WtSession, setup: *const WtPageSetup) -> i32 {
    let (Some(s), Some(w)) = (unsafe { self::session(session) }, unsafe { setup.as_ref() }) else {
        return -1;
    };
    let lengths =
        [w.paper_width, w.paper_height, w.header, w.footer, w.binding_left, w.binding_right, w.wrap];
    let paper = Paper::of_size(w.paper_width, w.paper_height, w.scale as u16);
    let (Some(mut paper), true) = (paper, lengths.iter().all(|n| (0.0..=10_000.0).contains(n))) else {
        return -1;
    };
    let points = |n: f64| Twips((n * 20.0).round() as i32);
    paper.binding = [points(w.binding_left), points(w.binding_right)];
    paper.width = Twips(paper.width.0 - paper.binding[0].0 - paper.binding[1].0);
    (paper.header, paper.footer, paper.wrap) = (points(w.header), points(w.footer), points(w.wrap));
    paper.columns = w.columns.clamp(1, 40) as u8;
    paper.fixed_bands = w.fixed_bands != 0;
    paper.alternate = w.alternate != 0;
    paper.fractional = w.fractional != 0;
    paper.ruler = w.ruler.min(1000) as u16;
    let numbering = Numbering {
        first_page: w.first_page.min(u16::MAX.into()) as u16,
        first_note: w.first_note.clamp(1, u16::MAX.into()) as u16,
        auto_notes: w.auto_notes != 0,
    };
    if s.set_page_setup(PageSetup { paper, numbering }) { 0 } else { -1 }
}

/// File ▸ WriteNow Preferences…, the settings that the core knows: quotation marks typed as they
/// are instead of curly, a ruler in centimetres instead of inches, and whether the text of a style
/// loses what was changed in it by hand when the style is edited. The shell keeps them and tells
/// every session.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_preferences(
    session: *mut WtSession,
    straight_quotes: bool,
    centimetres: bool,
    drop_changes: bool,
) {
    if let Some(s) = unsafe { self::session(session) } {
        (s.straight_quotes, s.centimetres, s.drop_changes) = (straight_quotes, centimetres, drop_changes);
    }
}

/// View ▸ Hide Graphics / Show Graphics: returns whether pictures are now hidden: the shell draws
/// a grey box in the place of each. With `query` nonzero it only tells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_graphics_hidden(session: *mut WtSession, query: i32) -> bool {
    unsafe { self::session(session) }.is_some_and(|s| {
        if query == 0 {
            s.hide_graphics = !s.hide_graphics;
        }
        s.hide_graphics
    })
}

/// Gives an image's pixels to the caller, or null without one.
///
/// # Safety
/// `width` and `height` must be writable or null.
unsafe fn give_pixels(image: Option<pict::Image>, width: *mut u32, height: *mut u32) -> *mut u8 {
    let Some(image) = image else { return std::ptr::null_mut() };
    for (to, n) in [(width, image.width), (height, image.height)] {
        if let Some(to) = unsafe { to.as_mut() } {
            *to = n as u32;
        }
    }
    Box::into_raw(image.rgba.into_boxed_slice()).cast()
}

/// The picture with this `id` in wt_view_json's or wt_print_json's pieces, as JSON: its size and what it is
/// made of (writethen.h says how). Null for a picture WriteThen cannot draw.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_picture_json(session: *mut WtSession, id: usize) -> *mut c_char {
    let Some(WtSession(s, Pictures(all, drawn, _), ..)) = (unsafe { whole(session) }) else {
        return std::ptr::null_mut();
    };
    let pict = id.checked_sub(1).and_then(|i| all.get(i));
    *drawn = pict.and_then(|p| pict::layers(p, s.metrics())).map(|picture| (id, picture));
    drawn.as_ref().map_or(std::ptr::null_mut(), |(_, picture)| into_c(picture_json(picture)))
}

/// The pixels of one of its layers, the first being 0, once after each wt_picture_json: four bytes each, red,
/// green, blue and alpha, row by row from the top; `width` times `height` of them. Give them back with
/// wt_bytes_free, whose `len` is 4 × width × height. Null for a layer without pixels.
///
/// # Safety
/// `session` must be a live session, `width` and `height` writable or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_picture_pixels(
    session: *mut WtSession,
    id: usize,
    layer: usize,
    width: *mut u32,
    height: *mut u32,
) -> *mut u8 {
    let drawn = unsafe { whole(session) }.and_then(|s| s.1.1.as_mut()).filter(|(drawn, _)| *drawn == id);
    let image = drawn.and_then(|(_, picture)| match picture.layers.get_mut(layer)? {
        Layer::Paint { image, .. } | Layer::Invert { image, .. } if !image.rgba.is_empty() => {
            Some(pict::Image { rgba: std::mem::take(&mut image.rgba), ..*image })
        }
        _ => None,
    });
    unsafe { give_pixels(image, width, height) }
}

fn picture_json(picture: &Picture) -> String {
    let text = |t: &pict::Text| {
        let whole = t.width / t.scale[0];
        let ends = t.pieces.iter().skip(1).map(|p| p.0).chain([whole]);
        let look = look_json(&t.format);
        let piece = |((x, text), end): (&(f64, String), f64)| {
            let text = json_string(&text.chars().map(|c| shown_in(&t.format.font, c)).collect::<String>());
            format!(r#"{{"x":{x},"text":{text},"width":{},{look}}}"#, end - x)
        };
        let pieces: Vec<String> = t.pieces.iter().zip(ends).map(piece).collect();
        format!(
            r#"{{"text":{{"x":{},"y":{},"across":{},"down":{},"inverts":{},"clip":{},"pieces":[{}]}}}}"#,
            t.x,
            t.y,
            t.scale[0],
            t.scale[1],
            t.inverts,
            t.clip.map_or("null".to_owned(), |clip| format!("{clip:?}")),
            pieces.join(",")
        )
    };
    let layer = |layer: &Layer| match layer {
        Layer::Paint { place, .. } => format!(r#"{{"paint":{place:?}}}"#),
        Layer::Invert { place, .. } => format!(r#"{{"invert":{place:?}}}"#),
        Layer::Text(t) => text(t),
    };
    let layers: Vec<String> = picture.layers.iter().map(layer).collect();
    format!(
        r#"{{"width":{},"height":{},"density":{},"layers":[{}]}}"#,
        picture.width,
        picture.height,
        picture.density(),
        layers.join(",")
    )
}

/// The pictures in what is on the session's clipboard (`of` 0) or in the document (1), as JSON (writethen.h
/// says how), for wt_picture_png. Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_pictures_json(session: *mut WtSession, of: i32) -> *mut c_char {
    let Some(WtSession(s, pictures, ..)) = (unsafe { whole(session) }) else {
        return std::ptr::null_mut();
    };
    let doc = if of == 1 { Some(s.document()) } else { s.clipboard_document() };
    let mut ids: Vec<usize> = Vec::new();
    for graphic in doc.iter().flat_map(Document::pictures) {
        let id = pictures.id(graphic);
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    let alone = s.clipboard_picture().filter(|_| of != 1);
    let alone = alone.map_or("null".to_owned(), |g| graphic_json(pictures.id(g), g.frame(), g));
    into_c(format!(r#"{{"ids":{ids:?},"alone":{alone}}}"#))
}

/// Gives the PNG file of a whole picture, for wt_export's and wt_clipboard_text's RTF, for as long as the
/// session lives.
///
/// # Safety
/// `session` must be a live session and `data` point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_picture_png(session: *mut WtSession, id: usize, data: *const u8, len: usize) {
    if let (Some(s), false) = (unsafe { whole(session) }, data.is_null()) {
        s.1.2.insert(id, unsafe { std::slice::from_raw_parts(data, len) }.into());
    }
}

fn graphic_json(id: usize, frame: [f64; 4], graphic: &Graphic) -> String {
    format!(r#"{{"id":{id},"frame":{frame:?},"picture":{:?}}}"#, graphic.picture())
}

/// File ▸ Insert Document/Graphic… with the bytes of a WriteNow or MacWrite document: 0, or -1 if they are
/// none.
///
/// # Safety
/// `session` must be a live session and `data` point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_document(session: *mut WtSession, data: *const u8, len: usize) -> i32 {
    let Some(s) = (unsafe { self::session(session) }) else { return -1 };
    if data.is_null() {
        return -1;
    }
    let bytes = unsafe { std::slice::from_raw_parts(data, len) };
    let doc = macwrite::read_to_insert(bytes, s.metrics()).or_else(|| wn2::read_any(bytes).ok());
    let Some(doc) = doc else { return -1 };
    s.insert_document(doc);
    0
}

/// The same with a text file, as wt_session_open_text takes it.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_text(session: *mut WtSession, text: *const c_char, line_breaks: i32) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    if let Some(doc) = unsafe { text_document(text, line_breaks) } {
        s.insert_document(doc);
    }
}

/// The same with a PICT file (with the 512 bytes such a file starts with,
/// or without): 0, or -1 if it is none that WriteThen can draw.
///
/// # Safety
/// `session` must be a live session and `data` point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_pict(session: *mut WtSession, data: *const u8, len: usize) -> i32 {
    let Some(s) = (unsafe { self::session(session) }) else { return -1 };
    if data.is_null() {
        return -1;
    }
    let data = unsafe { std::slice::from_raw_parts(data, len) };
    let pict = data.get(512..).into_iter().chain([data]).find_map(|p| {
        pict::draw(p)?;
        Some((p, pict::size(p)?))
    });
    let Some((pict, (width, height))) = pict else { return -1 };
    let (Ok(width), Ok(height)) = (u16::try_from(width), u16::try_from(height)) else { return -1 };
    s.insert_graphic(Graphic::new(width, height, pict.to_vec()));
    0
}

/// The same with an image of `width` by `height` pixels, as wt_picture_pixels gives them, to show at
/// `across` by `down` points: 0, or -1 if it is too large (4000 pixels either way).
///
/// # Safety
/// `session` must be a live session and `rgba` point at 4 × width × height bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_image(
    session: *mut WtSession,
    rgba: *const u8,
    width: u32,
    height: u32,
    across: u16,
    down: u16,
) -> i32 {
    let Some(s) = (unsafe { self::session(session) }) else { return -1 };
    if rgba.is_null() || !(1..=4000).contains(&width) || !(1..=4000).contains(&height) {
        return -1;
    }
    let (width, height) = (width as usize, height as usize);
    let rgba = unsafe { std::slice::from_raw_parts(rgba, 4 * width * height) };
    match Graphic::from_rgba(width, height, rgba, (across.max(1), down.max(1))) {
        Some(graphic) => s.insert_graphic(graphic),
        None => return -1,
    }
    0
}

/// Format ▸ Insert Horizontal Line… with the dialog's choices: `line` 0 to 23 and `fill` 0 to 20,
/// the items of its pop-ups from the top. Returns the choices, `line` + 256 × `fill`, which the
/// dialog shows the next time; with a negative `line` it only tells.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_line(session: *mut WtSession, line: i32, fill: i32) -> i32 {
    unsafe { self::session(session) }.map_or(0, |s| {
        if line >= 0 {
            let item = |n: i32, count: u8| n.clamp(0, i32::from(count) - 1) as u8;
            s.line = HorizontalLine {
                line: item(line, HorizontalLine::LINES),
                fill: item(fill, HorizontalLine::FILLS),
            };
            s.insert_horizontal_line();
        }
        i32::from(s.line.line) + 256 * i32::from(s.line.fill)
    })
}

/// How such a line looks, `across` points wide, for the dialog: pixels as wt_picture_pixels gives them.
///
/// # Safety
/// `width` and `height` must be writable or null.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_line_image(
    line: u8,
    fill: u8,
    across: u16,
    width: *mut u32,
    height: *mut u32,
) -> *mut u8 {
    let graphic = HorizontalLine { line, fill }.graphic(across.clamp(1, 2000));
    unsafe { give_pixels(pict::draw(graphic.pict()), width, height) }
}

/// The screen that the documents' windows are laid out on: its size, the smallest a window gets, and how
/// high a window's title is.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WtScreen {
    pub width: f64,
    pub height: f64,
    pub smallest_width: f64,
    pub smallest_height: f64,
    pub title: f64,
}

/// View ▸ Clean Up Windows…: where one of the five arrangements puts `count` windows as wide as `widths`
/// say, as writethen.h has it.
///
/// # Safety
/// `widths` must point at `count` numbers, `screen` at a `WtScreen`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_arrangement_json(
    arrangement: u32,
    widths: *const f64,
    count: usize,
    screen: *const WtScreen,
) -> *mut c_char {
    let widths = if count == 0 { &[] } else { unsafe { std::slice::from_raw_parts(widths, count) } };
    let on = unsafe { *screen };
    let arrangement = Arrangement::ALL.get(arrangement as usize).copied().unwrap_or(Arrangement::Fanned);
    let smallest = (on.smallest_width, on.smallest_height);
    let frames = arrangement.frames(widths, (on.width, on.height), smallest, on.title);
    into_c(rects_json(&frames))
}

/// Sets how tall the window shows the document, in points: headers, footers and notes are
/// laid out only for the pages in view. So much of it is `above` the first page at the start.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_window_height(session: *mut WtSession, height: f64, above: f64) {
    if let Some(s) = unsafe { self::session(session) } {
        (s.window_height, s.above) = (height.max(0.0), above.max(0.0));
    }
}

/// What a screen reader is given, as writethen.h says: the lines round the insertion point, as text.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_reading_json(session: *mut WtSession) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let r = s.reading();
        let lines = if r.lines.is_empty() { String::new() } else { format!(r#","lines":{:?}"#, r.lines) };
        into_c(format!(
            r#"{{"text":{},"start":{},"end":{},"backward":{},"place":{}{lines}}}"#,
            json_string(&r.text),
            r.selected.start,
            r.selected.end,
            r.backward,
            json_string(&r.place)
        ))
    })
}

/// How much of the text that is: more than the page where somebody listens (`on`), and with no break at the end of
/// a line that goes on in the next (`joined`).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_reads(session: *mut WtSession, on: bool, joined: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        s.reads = Reads { on, joined };
    }
}

/// Selects from `start` to `end` of the text that `wt_reading_json` gives now, in its units.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_read_at(session: *mut WtSession, start: u32, end: u32, backward: bool) {
    if let Some(s) = unsafe { self::session(session) } {
        s.read_at(start.min(end) as usize..end as usize, backward);
    }
}

/// Where a part of that text shows, or as much of it as its first line has, as wt_view_json has its "caret"; null
/// if it does not.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_read_rect_json(session: *mut WtSession, start: u32, end: u32) -> *mut c_char {
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let rect = s.read_rect(start.min(end) as usize..end as usize);
        into_c(rect.as_ref().map_or_else(|| "null".to_owned(), rect_json))
    })
}

/// The place in that text of the character that shows at a point of the view, or -1 where none of it does.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_read_point(session: *mut WtSession, x: f64, y: f64) -> i32 {
    unsafe { self::session(session) }.and_then(|s| s.read_point(x, y)).map_or(-1, |n| n as i32)
}

/// Types text in the place of a part of the text that `wt_reading_json` gives now, in its units; without a text it
/// only takes that part out.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_type_over(session: *mut WtSession, start: u32, end: u32, text: *const c_char) {
    if let (Some(s), Some(t)) = unsafe { (self::session(session), self::text(text)) } {
        s.type_over(start.min(end) as usize..end as usize, t);
    }
}

/// Tells how far the window is scrolled: the y in the view's coordinates at its top. The core
/// moves it too, to follow the insertion point and for Home, End, Page Up and Page Down:
/// wt_view_json's "scroll" is where it stands.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_scroll(session: *mut WtSession, y: f64) {
    if let Some(s) = unsafe { self::session(session) } {
        s.scrolled(y);
    }
}

/// Sets the clock that Insert Date/Time… and its markers use, in local time: month 1 to 12,
/// hour 0 to 23. The shell keeps it current.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_clock(
    session: *mut WtSession,
    year: u16,
    month: u8,
    day: u8,
    hour: u8,
    minute: u8,
) {
    if let Some(there) = unsafe { whole(session) } {
        let clock = writethen_core::clock::Clock { year, month, day, hour, minute };
        if clock != there.0.clock() {
            shows_now(there, |s| s.set_clock(clock));
        }
    }
}

/// Format ▸ Insert Page # (0), Insert Soft Hyphen (1), Page Break (2), Column Break (3) and
/// Insert Date/Time… (4, which opens its dialog: see wt_date_time).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert(session: *mut WtSession, what: i32) {
    use writethen_core::document::{Break, special};
    if let Some(s) = unsafe { self::session(session) } {
        match what {
            0 => s.insert_special(special::PAGE_NUMBER),
            1 => s.insert_special(special::SOFT_HYPHEN),
            2 => s.insert_break(Break::Page),
            3 => s.insert_break(Break::Column),
            4 => s.open_date_time(),
            _ => {}
        }
    }
}

/// The Insert Date/Time… dialog: returns its state as bits (1 open, 2 Time chosen rather than
/// Date, 4 Updating Marker rather than Fixed Text) after `action`: 0 nothing, 1 Date, 2 Time,
/// 3 Fixed Text, 4 Updating Marker, 5 OK, 6 Cancel. The choices stay for the next time.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_date_time(session: *mut WtSession, action: i32) -> u32 {
    unsafe { self::session(session) }.map_or(0, |s| {
        match action {
            1 => s.date_time.time = false,
            2 => s.date_time.time = true,
            3 => s.date_time.marker = false,
            4 => s.date_time.marker = true,
            5 if s.date_time_open => s.insert_date_time(),
            6 => s.date_time_open = false,
            _ => {}
        }
        u32::from(s.date_time_open) | u32::from(s.date_time.time) << 1 | u32::from(s.date_time.marker) << 2
    })
}

/// What the marker of the date, or with `time` not 0 of the time, shows now.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_date_text(session: *mut WtSession, time: i32) -> *mut c_char {
    let Some(s) = (unsafe { self::session(session) }) else { return std::ptr::null_mut() };
    into_c(if time == 0 { s.clock().date_text(language()) } else { s.clock().time_text(language()) })
}

/// Puts a date or time in the text as the shell writes it.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_dated(session: *mut WtSession, text: *const c_char) {
    if let Some(s) = unsafe { self::session(session) } {
        s.insert_dated(&unsafe { CStr::from_ptr(text) }.to_string_lossy());
    }
}

/// Format ▸ Insert Table with the dialog's choices: `format` 1 to 8 (the dialog's pictures,
/// row by row), `columns` and `rows`. A table too tall for a page brings an alert instead.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_table(session: *mut WtSession, format: u8, columns: u32, rows: u32) {
    if let Some(s) = unsafe { self::session(session) } {
        s.insert_table_with(format, columns as usize, rows as usize);
    }
}

/// What the Format menu offers for tables: 0 nothing, 1 Insert Table, 2 Text to Table (text is
/// selected), 3 Table to Text (the insertion point is in a table).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_item(session: *mut WtSession) -> i32 {
    match unsafe { self::session(session) }.map(|s| s.table_item()) {
        None => 0,
        Some(TableItem::Insert) => 1,
        Some(TableItem::FromText) => 2,
        Some(TableItem::ToText) => 3,
    }
}

/// Format ▸ Text to Table with the dialog's choice, `format` 1 to 8: a row for each selected
/// paragraph, a cell for each piece between tabs.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_text_to_table(session: *mut WtSession, format: u8) {
    if let Some(s) = unsafe { self::session(session) } {
        s.text_to_table(format);
    }
}

/// Format ▸ Table to Text: the table with the insertion point becomes lines of text.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_to_text(session: *mut WtSession) {
    if let Some(s) = unsafe { self::session(session) } {
        s.table_to_text();
    }
}

/// The table palette, shown while `wt_view_json`'s "palette" is true: tools 1 to 7 from the
/// top (add columns, add rows, remove columns, remove rows, cut into rows, cut into columns,
/// join the chosen cells). Returns 0, or 1 for what WriteThen does not do yet. Alerts come up in
/// the view's "alert".
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_tool(session: *mut WtSession, tool: i32) -> i32 {
    unsafe { self::session(session) }.map_or(0, |s| i32::from(s.table_tool(tool).is_err()))
}

/// The table palette's tool 8: fills the chosen cells with a colour (16 bits a component).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_fill(session: *mut WtSession, red: u16, green: u16, blue: u16) {
    if let Some(s) = unsafe { self::session(session) } {
        s.fill_cells(writethen_core::format::Rgb { red, green, blue });
    }
}

/// The table palette's tool 9, the Borders dialog's OK: six line styles for the chosen cells,
/// for the top, right, bottom and left edges and the level and the upright lines inside; -1
/// leaves a line as it is. The styles are those of [`writethen_core::table::line`], 0 for none.
///
/// # Safety
/// `session` must be a live session and `styles` point to six numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_borders(session: *mut WtSession, styles: *const i32) {
    let Some(s) = (unsafe { self::session(session) }) else { return };
    if styles.is_null() {
        return;
    }
    let styles = unsafe { std::slice::from_raw_parts(styles, 6) };
    let style =
        |k: usize| u8::try_from(styles[k]).ok().filter(|s| writethen_core::table::line::STYLES.contains(s));
    s.set_borders(std::array::from_fn(style));
}

/// The style that one of those six lines has now, or -1 where the chosen cells differ in it.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_table_border(session: *mut WtSession, line: u32) -> i32 {
    let styles = unsafe { self::session(session) }.map(|s| s.borders()).unwrap_or_default();
    styles.get(line as usize).copied().flatten().map_or(-1, i32::from)
}

/// How many cells are chosen in the table the insertion point is in: 0 outside a table. With
/// more than one, the Borders dialog also offers the lines inside.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_chosen_cells(session: *mut WtSession) -> usize {
    unsafe { self::session(session) }.map_or(0, |s| s.chosen_cells())
}

/// Whether the chosen cells can be joined: 1 if there are several and no other cell lies between them.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_can_join(session: *mut WtSession) -> i32 {
    unsafe { self::session(session) }.is_some_and(|s| s.can_join()).into()
}

/// Bytes for the shell, which gives them back with wt_bytes_free, and their number in `len`.
unsafe fn give_bytes(bytes: Vec<u8>, len: *mut usize) -> *mut u8 {
    if let Some(len) = unsafe { len.as_mut() } {
        *len = bytes.len();
    }
    Box::into_raw(bytes.into_boxed_slice()).cast()
}

/// Saves the document as WriteNow 4, with where its window is; returns the bytes and puts their number
/// in `len`.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_save(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(s) = (unsafe { self::session(session) }) else { return std::ptr::null_mut() };
    unsafe { give_bytes(s.saved(&s.place()), len) }
}

/// The same as WriteNow 2.2, which keeps less (spec/file-format-2.md); null if it is too long for that.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_save_older(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(WtSession(s, _, _, kept)) = (unsafe { whole(session) }) else { return std::ptr::null_mut() };
    let doc = s.document();
    let older = wn2::write_at(&doc, &s.place());
    kept.said = if older.is_some() {
        wn2::said(&doc, s.language())
    } else {
        Some(s.language().say(wn2::TOO_LARGE, ""))
    };
    older.map_or(std::ptr::null_mut(), |bytes| unsafe { give_bytes(bytes, len) })
}

/// The same as MacWrite, which keeps less still (spec/macwrite.md); null if it is too long for that.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_save_macwrite(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(WtSession(s, _, _, kept)) = (unsafe { whole(session) }) else { return std::ptr::null_mut() };
    let (bytes, said) = match macwrite::write(&s.document(), s.metrics()) {
        Ok(copy) => {
            let said = copy.said(s.language());
            (Some(copy.bytes), said)
        }
        Err(refused) => (None, Some(s.language().say(&refused.to_string(), ""))),
    };
    kept.said = said;
    bytes.map_or(std::ptr::null_mut(), |bytes| unsafe { give_bytes(bytes, len) })
}

/// The same as Word's .docx (docs/docx.md), with the PNG files that wt_picture_png gave of the pictures.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_save_docx(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(WtSession(s, pictures, _, kept)) = (unsafe { whole(session) }) else {
        return std::ptr::null_mut();
    };
    let written = s.export_docx(&|graphic| pictures.png(graphic));
    (kept.said, kept.of_copy) = (written.said(s.language()), written.lost());
    unsafe { give_bytes(written.bytes, len) }
}

/// What to tell the user about the last copy of wt_save_older, wt_save_macwrite or wt_save_docx: once it is saved,
/// what the format does not have of it, or why there is none; null if there is nothing to tell. Free with
/// wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_copy_said(session: *mut WtSession) -> *mut c_char {
    let said = unsafe { session.as_ref() }.and_then(|session| session.3.said.clone());
    said.map_or(std::ptr::null_mut(), into_c)
}

/// What would be lost if what wt_save_docx gave last became the document's own file, as a list in a sentence, to ask
/// about before it is written: "2 comments and highlighting". Null if there is nothing, or nothing that the user has
/// not agreed to before (`wt_docx_agreed`). With `replaces` it takes the place of the file that the document was
/// opened from, and what WriteThen left out of that counts too. Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_docx_lost(session: *mut WtSession, replaces: bool) -> *mut c_char {
    let said = unsafe { session.as_ref() }
        .and_then(|WtSession(s, _, _, kept)| kept.lost(replaces).beside(&kept.told[1]).said(s.language()));
    said.map_or(std::ptr::null_mut(), into_c)
}

/// The user agrees to lose all that `wt_docx_lost` tells with the same `replaces`, and is not asked about it again as long as the document is saved as .docx.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_docx_agreed(session: *mut WtSession, replaces: bool) {
    if let Some(WtSession(_, _, _, kept)) = unsafe { whole(session) } {
        kept.told[1] = kept.told[1].and(kept.lost(replaces));
    }
}

/// File ▸ Save As Default Document: the document as `wt_save` gives it, with the place of the
/// selection, for `wt_session_new_from`. It does not count as saved.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_default_document(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(s) = (unsafe { self::session(session) }) else { return std::ptr::null_mut() };
    let at = WindowPlace {
        part: Part::Body,
        selection: s.main_place(),
        switches: s.switches(),
        ..WindowPlace::start(&s.document().paper)
    };
    unsafe { give_bytes(s.saved(&at), len) }
}

/// Tells that the document as it is now goes to its file, for a shell in which the user may type on meanwhile: the next
/// `wt_saved` or `wt_saved_docx` is about it, and what was changed since is not saved. With `goes` false it did not come
/// to that.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_saving(session: *mut WtSession, goes: bool) {
    if let Some(WtSession(s, _, _, kept)) = unsafe { whole(session) } {
        kept.writing = goes.then(|| now(s));
    }
}

/// The document and its selection, as they are when it is saved: that ends a stretch of typing.
fn now(s: &mut Session<ShellMetrics>) -> (Document, Selection) {
    s.end_typing();
    (s.document(), s.main_place())
}

/// Whether the document is another than when it was made, opened or last given to `wt_saved`: also not after
/// Undo or Redo has brought back what it was then. Which cells are chosen in a table makes no difference. One made of
/// a file of another kind is changed until it is saved, in WriteNow's habits.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_changed(session: *mut WtSession) -> bool {
    unsafe { session.as_mut() }.is_some_and(|session| {
        let WtSession(s, _, _, kept) = &*session;
        let changed = kept.brought_back || kept.made && s.habits() == Habits::WriteNow || differs(session);
        if !changed {
            // The shell lets its copy go, so that the same document is to be copied anew when it comes back.
            session.3.copied = None;
        }
        changed
    })
}

/// Whether the document is another than when it was made, opened or saved.
fn differs(WtSession(s, _, saved, kept): &WtSession) -> bool {
    let was = kept.empty.as_ref().filter(|_| s.habits() == Habits::WriteNow).unwrap_or(saved);
    !s.document().is_same_but_for_chosen(was)
}

/// Tells that the document has been saved, as it is now or was at `wt_saving`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_saved(session: *mut WtSession) {
    unsafe { is_saved(session, Told::default()) };
}

/// The same after the bytes of wt_save_docx were written to the document's own file.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_saved_docx(session: *mut WtSession) {
    // What was not in those bytes is not in the file any more.
    let agreed = unsafe { session.as_ref() }.map(|session| session.3.told[1]).unwrap_or_default();
    unsafe { is_saved(session, [Losses::default(), agreed]) };
}

unsafe fn is_saved(session: *mut WtSession, told: Told) {
    if let Some(WtSession(s, _, saved, kept)) = unsafe { whole(session) } {
        let (written, place) = kept.writing.take().unwrap_or_else(|| now(s));
        let before = std::mem::replace(saved, written);
        let at = kept.saved.unwrap_or(Selection::caret(Position::new(0, 0)));
        *kept = Kept { saved: Some(place), backup: Some((before, at)), told, ..Kept::default() };
    }
}

/// The document as `wt_save` gives it, for the copy that a shell keeps of a changed document in case it
/// never comes to saving; null if it is as it was the last time. Typing goes on as if nothing had been
/// asked. Free with wt_bytes_free.
///
/// # Safety
/// `session` must be a live session and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_copy(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    match unsafe { copy(session) } {
        Some(copy) => unsafe { give_bytes(copy.0.copy(&copy.1), len) },
        None => {
            unsafe { *len = 0 };
            std::ptr::null_mut()
        }
    }
}

/// A copy that is to be made, with what the user was told of the Word document that it is of.
pub struct WtCopy(ToWrite, Told);

unsafe fn copy(session: *mut WtSession) -> Option<WtCopy> {
    let WtSession(s, _, _, kept) = unsafe { whole(session) }?;
    let now = s.document();
    if kept.copied.as_ref() == Some(&now) {
        return None;
    }
    kept.copied = Some(now);
    Some(WtCopy(s.to_write(&s.place()), kept.told))
}

/// `wt_copy` in two parts, for shells in which nobody is to wait for it: this one is short, also for a book. What it
/// gives is the document as it is now, whatever happens to the session. Free with `wt_copy_free`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_copy_new(session: *mut WtSession) -> *mut WtCopy {
    unsafe { copy(session) }.map_or(std::ptr::null_mut(), |copy| Box::into_raw(Box::new(copy)))
}

/// The other part, on any thread: the bytes. Free with wt_bytes_free.
///
/// # Safety
/// `copy` must be from `wt_copy_new` and `len` writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_copy_bytes(copy: *const WtCopy, len: *mut usize) -> *mut u8 {
    let Some(copy) = (unsafe { copy.as_ref() }) else { return std::ptr::null_mut() };
    unsafe { give_bytes(copy.0.copy(&copy.1), len) }
}

/// # Safety
/// `copy` must come from `wt_copy_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_copy_free(copy: *mut WtCopy) {
    if !copy.is_null() {
        drop(unsafe { Box::from_raw(copy) });
    }
}

/// Tells that the document, just opened, is such a copy: it is a changed one. `file` is what the file has
/// that the document was in, for Revert to Saved, or null: then it has never been saved.
///
/// # Safety
/// `session` must be a live session and `file` null or point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_brought_back(session: *mut WtSession, file: *const u8, len: usize) {
    let Some(WtSession(s, _, saved, kept)) = (unsafe { whole(session) }) else { return };
    let bytes = (!file.is_null()).then(|| unsafe { std::slice::from_raw_parts(file, len) });
    let copied = Some(s.document());
    let was = bytes.and_then(|bytes| Some((writethen_core::wn::read(bytes).ok()?, bytes)));
    let told = kept.told;
    let Some((was, bytes)) = was else {
        *kept = Kept { brought_back: true, copied, told, ..Kept::default() };
        return;
    };
    let at = writethen_core::wn::place(bytes).unwrap_or(WindowPlace::start(&was.paper)).in_main_text();
    let backup = writethen_core::wn::backup(bytes).map(|(doc, at)| (doc, at.in_main_text()));
    *saved = was;
    *kept = Kept { saved: Some(at), backup, copied, told, ..Kept::default() };
}

/// The same of a document that was in this .docx.
///
/// # Safety
/// `session` must be a live session and `rich` live.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_rich_brought_back(rich: *mut WtRichText, session: *mut WtSession) {
    let (Some(rich), Some(WtSession(s, _, saved, kept))) =
        (unsafe { rich.as_mut() }, unsafe { whole(session) })
    else {
        return;
    };
    let copied = Some(s.document());
    let agreed = kept.told[1];
    let Some(was) = rich.read(s.metrics()) else {
        *kept = Kept { brought_back: true, copied, told: kept.told, ..Kept::default() };
        return;
    };
    *saved = was;
    let start = Selection::caret(Position::new(0, 0));
    *kept = Kept { saved: Some(start), copied, told: [rich.lost, agreed], ..Kept::default() };
}

/// What the File menu's Revert item does now: 1 Revert to Saved, for a document that is changed; 2
/// Revert to Backup, to the document as it was saved the time before; 0 nothing. One that was never saved goes back to
/// what it began as in WriteNow's habits, which is an empty one for a text file's words and a merge's letters (B1, B2);
/// in today's there is nothing saved to go back to.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_revert_item(session: *mut WtSession) -> i32 {
    let Some(session) = (unsafe { session.as_ref() }) else { return 0 };
    let WtSession(s, _, _, kept) = session;
    let has_saved = kept.saved.is_some();
    if !kept.brought_back && differs(session) {
        return i32::from(has_saved || s.habits() == Habits::WriteNow);
    }
    if has_saved && kept.backup.is_some() { 2 } else { 0 }
}

/// Goes back to the document that item tells of, as one step that Undo takes back. After Revert to
/// Backup it is a changed document: what was saved last stays, for Revert to Saved.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_revert(session: *mut WtSession) {
    let item = unsafe { wt_revert_item(session) };
    let Some(WtSession(s, _, saved, kept)) = (unsafe { whole(session) }) else { return };
    match (item, kept.saved, &kept.backup) {
        (1, at, _) => {
            // Only WriteNow's habits let one go back that was never saved.
            let to = kept.empty.as_mut().unwrap_or(saved);
            s.revert(to.clone(), at.unwrap_or(Selection::caret(Position::new(0, 0))));
            *to = s.document();
        }
        (2, _, Some((backup, at))) => s.revert(backup.clone(), *at),
        _ => {}
    }
}

/// The document in another format, in UTF-8: 0 as text, 1 as text with a line feed after each
/// line, 2 as RTF. Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_export(session: *mut WtSession, kind: i32) -> *mut c_char {
    unsafe { session.as_ref() }
        .map(|WtSession(s, pictures, ..)| match kind {
            2 => s.export_rtf(&|graphic| pictures.png(graphic)),
            _ => s.export_text(kind == 1),
        })
        .map_or(std::ptr::null_mut(), into_c)
}

/// What a paste would put in as a document of its own, for Edit ▸ Show Clipboard; null if nothing
/// was copied. Free with wt_session_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_clipboard_session(session: *mut WtSession, metrics: WtMetrics) -> *mut WtSession {
    let clip = unsafe { self::session(session) }.and_then(|s| s.clipboard_document());
    clip.map_or(std::ptr::null_mut(), |doc| start(Session::open(doc, ShellMetrics::new(metrics))))
}

/// What the session copied or cut last, for the system's clipboard: 0 as text (UTF-8), 1 as RTF.
/// Null if there is nothing. Free with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_clipboard_text(session: *mut WtSession, kind: i32) -> *mut c_char {
    unsafe { session.as_ref() }
        .and_then(|WtSession(s, pictures, ..)| match kind {
            1 => s.clipboard_rtf(&|graphic| pictures.png(graphic)),
            _ => s.clipboard_text(),
        })
        .map_or(std::ptr::null_mut(), into_c)
}

/// What the session copied or cut last with its pictures as files beside the text, for macOS's RTFD, as JSON
/// (writethen.h says how). Null if there is nothing, or no picture that has a PNG file (wt_picture_png). Free
/// with wt_string_free.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_clipboard_rtfd_json(session: *mut WtSession) -> *mut c_char {
    let Some(WtSession(s, pictures, ..)) = (unsafe { whole(session) }) else {
        return std::ptr::null_mut();
    };
    let files = RefCell::new(Vec::new());
    let rtf = s.clipboard_rtfd(&|graphic| {
        pictures.png(graphic)?;
        files.borrow_mut().push(graphic.clone());
        Some(format!("Picture {}.png", files.borrow().len()))
    });
    let files = files.into_inner();
    let (Some(rtf), false) = (rtf, files.is_empty()) else { return std::ptr::null_mut() };
    let files: Vec<String> = files.iter().map(|g| graphic_json(pictures.id(g), g.frame(), g)).collect();
    into_c(format!(r#"{{"rtf":{},"files":[{}]}}"#, json_string(&rtf), files.join(",")))
}

/// The same with everything it has, for `wt_set_clipboard` of another session. Null if there is
/// nothing. Free with wt_bytes_free.
///
/// # Safety
/// `session` must be a live session and `len` valid.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_clipboard(session: *mut WtSession, len: *mut usize) -> *mut u8 {
    let Some(bytes) = unsafe { self::session(session) }.and_then(|s| s.clipboard()) else {
        return std::ptr::null_mut();
    };
    unsafe { give_bytes(bytes, len) }
}

/// Gives Paste what `wt_clipboard` of another session gave. False if it is not that.
///
/// # Safety
/// `session` must be a live session and `data` point at `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_clipboard(session: *mut WtSession, data: *const u8, len: usize) -> bool {
    match unsafe { self::session(session) } {
        Some(s) if !data.is_null() => s.set_clipboard(unsafe { std::slice::from_raw_parts(data, len) }),
        _ => false,
    }
}

/// Gives Paste another program's text, as UTF-8 with any kind of line ends.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_set_clipboard_text(session: *mut WtSession, text: *const c_char) {
    if let (Some(s), false) = (unsafe { self::session(session) }, text.is_null()) {
        s.set_clipboard_text(&unsafe { CStr::from_ptr(text) }.to_string_lossy());
    }
}

/// # Safety
/// `s` must come from this library and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

/// # Safety
/// `bytes` and `len` must come from this library, and `bytes` not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_bytes_free(bytes: *mut u8, len: usize) {
    if !bytes.is_null() {
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes, len)) });
    }
}

fn json_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// How a piece of text looks, as the members of its object.
fn look_json(f: &CharFormat) -> String {
    format!(
        r#""font":{},"size":{},"style":{},"color":[{},{},{}],"vertical":{},"underline":{},"strike":{}"#,
        json_string(&f.font),
        f.size,
        style_bits(f),
        f.color.red,
        f.color.green,
        f.color.blue,
        vertical_number(f.vertical),
        f.underline as u8,
        f.strike
    )
}

/// The pieces of a line `height` tall with its text on `baseline`: nothing of a picture shows
/// outside its line.
fn pieces_json(height: f64, baseline: f64, pieces: &[Piece], pictures: &mut Pictures) -> String {
    let pieces: Vec<String> = pieces
        .iter()
        .flat_map(Piece::drawn)
        .map(|p| {
            let f = &p.format;
            let graphic = p.graphic.as_deref().map_or(String::new(), |g| {
                let raised = f64::from(p.format.vertical.shift());
                let [top, left, bottom, right] = g.frame();
                let (top, bottom) = (top.max(raised - baseline), bottom.min(height - baseline + raised));
                format!(r#","graphic":{}"#, graphic_json(pictures.id(g), [top, left, bottom, right], g))
            });
            let width = p.width.map_or(String::new(), |w| format!(r#","width":{w}"#));
            // The shells count a text's places in UTF-16.
            let place = |from: usize| p.text[..from].encode_utf16().count();
            let wide = |w: &Spread| if w.wide == 1.0 { String::new() } else { format!(",{:.4}", w.wide) };
            let words = p.words.iter();
            let words = words.map(|w| format!("[{},{},{:.4}{}]", place(w.from), w.x, w.spread, wide(w)));
            let words = match words.collect::<Vec<_>>() {
                words if words.is_empty() => String::new(),
                words => format!(r#","words":[{}]"#, words.join(",")),
            };
            format!(
                r#"{{"x":{},"text":{}{width}{words},{}{graphic}}}"#,
                p.x,
                json_string(&p.text.chars().map(|c| shown_in(&f.font, c)).collect::<String>()),
                look_json(f),
            )
        })
        .collect();
    format!("[{}]", pieces.join(","))
}

fn line_json(top: f64, height: f64, baseline: f64, pieces: &[Piece], pictures: &mut Pictures) -> String {
    format!(
        r#"{{"top":{},"height":{},"baseline":{},"pieces":{}}}"#,
        top,
        height,
        baseline,
        pieces_json(height, baseline, pieces, pictures)
    )
}

/// A view line with its markers' icons: `"icons":[{"marker":"header","x":…,"y":…}]`, each 9
/// points square, `y` from the line's top.
fn view_line_json(l: &writethen_core::view::ViewLine, pictures: &mut Pictures) -> String {
    use writethen_core::view::Marker;
    let icons: Vec<String> = l
        .icons
        .iter()
        .map(|i| {
            let marker = match i.marker {
                Marker::Header => "header",
                Marker::Footer => "footer",
                Marker::Footnote => "footnote",
                Marker::PageNumber => "page",
                Marker::Date => "date",
                Marker::Time => "time",
                Marker::SoftHyphen => "hyphen",
            };
            format!(r#"{{"marker":"{marker}","x":{},"y":{}}}"#, i.rect.x, i.rect.y)
        })
        .collect();
    let invisibles: Vec<String> = l
        .invisibles
        .iter()
        .map(|i| {
            use writethen_core::view::Invisible;
            let (kind, r) = match *i {
                Invisible::Space { x, y } => ("space", Rect { x, y, width: 1.0, height: 1.0 }),
                Invisible::Tab { rect } => ("tab", rect),
                Invisible::Paragraph { rect } => ("paragraph", rect),
            };
            format!(
                r#"{{"kind":"{kind}","x":{},"y":{},"width":{},"height":{}}}"#,
                r.x, r.y, r.width, r.height
            )
        })
        .collect();
    let line = line_json(l.top, l.height, l.baseline, &l.pieces, pictures);
    format!(
        r#"{},"icons":[{}],"invisibles":[{}]}}"#,
        &line[..line.len() - 1],
        icons.join(","),
        invisibles.join(",")
    )
}

/// Print Preview's layout as JSON, for a room of `width` by `height` pixels and `count` printed
/// pages (`writethen_core::preview`): `view` 0 (one page), 1 (two) or 2 (many), or spreads with
/// `facing`; first the row that `page` (counted from 0) is on, moved on by `turn` rows, as far as
/// there are rows: `{"pages":[{"page":0,"rect":{…},"label":{…} or null}],"blanks":[…],"row":0,
/// "rows":3,"visible":1,"first":0}`. Draw `wt_print_json`'s pages reduced into the rectangles; the
/// blanks are the empty halves of the first and last spread. Pass `first` back as `page`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
#[allow(clippy::too_many_arguments)]
pub unsafe extern "C" fn wt_preview_json(
    session: *mut WtSession,
    width: f64,
    height: f64,
    count: u32,
    view: i32,
    facing: bool,
    page: u32,
    turn: i32,
) -> *mut c_char {
    use writethen_core::preview::{self, PreviewView};
    unsafe { self::session(session) }.map_or(std::ptr::null_mut(), |s| {
        let paper = s.document().paper;
        let paper = (paper.full_width().as_points(), paper.height.as_points());
        let view = match view {
            1 => PreviewView::Two,
            2 => PreviewView::Many,
            _ => PreviewView::One,
        };
        let shown = preview::layout(
            (width, height),
            paper,
            count as usize,
            (view, facing),
            page as usize,
            turn as isize,
        );
        let pages: Vec<String> = shown
            .pages
            .iter()
            .map(|p| {
                let label = p.label.as_ref().map_or_else(|| "null".to_owned(), rect_json);
                format!(r#"{{"page":{},"rect":{},"label":{}}}"#, p.page, rect_json(&p.rect), label)
            })
            .collect();
        let blanks: Vec<String> = shown.blanks.iter().map(rect_json).collect();
        into_c(format!(
            r#"{{"pages":[{}],"blanks":[{}],"row":{},"rows":{},"visible":{},"first":{}}}"#,
            pages.join(","),
            blanks.join(","),
            shown.row,
            shown.rows,
            shown.visible,
            shown.first
        ))
    })
}

/// How far down a page at full size is scrolled in a room `height` pixels tall so that the point
/// `at` points down the page is in the middle, with 8 pixels of grey above and below the page.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_preview_zoomed(session: *mut WtSession, height: f64, at: f64) -> f64 {
    unsafe { self::session(session) }
        .map_or(0.0, |s| writethen_core::preview::zoomed(height, s.document().paper.height.as_points(), at))
}

/// The printed page, counted from 0, that the insertion point or the start of the selection is
/// on: what Print Preview opens with.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_selection_page(session: *mut WtSession) -> u32 {
    unsafe { self::session(session) }.map_or(0, |s| s.selection_page() as u32)
}

/// The metrics text is printed with: markers hidden, date and time fields as the clock gives
/// them.
fn printing<'a>(
    metrics: &'a dyn writethen_core::layout::Metrics,
    date: &'a str,
    time: &'a str,
) -> writethen_core::layout::Shown<'a> {
    writethen_core::layout::Shown { metrics, markers: false, page_icons: false, date, time }
}

fn rect_json(r: &Rect) -> String {
    let mut out = String::new();
    put_rect(&mut out, r);
    out
}

/// A list of them. A view has all of a book's pages, after every letter.
fn rects_json(rects: &[Rect]) -> String {
    let mut out = String::with_capacity(2 + 64 * rects.len());
    out.push('[');
    for (n, r) in rects.iter().enumerate() {
        out.push_str(if n == 0 { "" } else { "," });
        put_rect(&mut out, r);
    }
    out + "]"
}

fn put_rect(out: &mut String, r: &Rect) {
    for (name, n) in
        [(r#"{"x":"#, r.x), (r#","y":"#, r.y), (r#","width":"#, r.width), (r#","height":"#, r.height)]
    {
        out.push_str(name);
        // Most are whole, and those are written many times as fast.
        let whole = n as i64;
        let written =
            if whole != 0 && whole as f64 == n { write!(out, "{whole}") } else { write!(out, "{n}") };
        written.expect("a string takes all");
    }
    out.push('}');
}

/// A table cell as JSON (see `wt_print_json`).
fn cell_box_json(b: &print::CellBox) -> String {
    let strokes = b.strokes();
    let rects = |dotted: bool| {
        let rects = strokes.iter().filter(|s| s.dotted == dotted);
        let rects = rects
            .map(|s| format!(r#"{{"x":{},"y":{},"width":{},"height":{}}}"#, s.x, s.y, s.width, s.height));
        rects.collect::<Vec<_>>().join(",")
    };
    format!(
        r#"{{"x":{},"y":{},"width":{},"height":{},"fill":[{},{},{}],"rules":[{}],"dotted":[{}]}}"#,
        b.x,
        b.y,
        b.width,
        b.height,
        b.fill.red,
        b.fill.green,
        b.fill.blue,
        rects(false),
        rects(true)
    )
}

/// The printed pages as JSON: `{"paper":[width,height],"scale":100,"pages":[{"number":1,"rules":
/// [{"x":…,"y":…,"width":…,"height":…},…],"lines":[…],"boxes":[…]}]}`, lines as in
/// `wt_view_json` with `top` in points from the paper's top edge and x from its left edge. The
/// page is to be printed at `scale` percent (Page Setup's Reduce or Enlarge). The rules are
/// those above the footnotes. The boxes are table cells,
/// `{"x":…,"y":…,"width":…,"height":…,"fill":[r,g,b],"rules":[…],"dotted":[…]}`: fill
/// the rectangles of all, then draw their lines, rectangles as in `wt_view_json`: the rules black,
/// the dotted ones black for a point, white for a point and so on, from their start
/// ([`print::CellBox::strokes`]).
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_print_json(session: *mut WtSession) -> *mut c_char {
    let Some(WtSession(s, pictures, ..)) = (unsafe { whole(session) }) else { return std::ptr::null_mut() };
    let printed = WtPrinted::new(s);
    let mut out = format!("{},{}", printed.paper_json(), r#""pages":["#);
    // One after the other into the same text: of a book it is tens of megabytes.
    for k in 0..printed.pages.len() {
        out += if k == 0 { "" } else { "," };
        out += &printed.page_json(k, s.metrics(), pictures);
    }
    into_c(out + "]}")
}

/// A document as it goes on paper, as it was when that was asked for: for shells that want the pages of
/// `wt_print_json` one by one.
pub struct WtPrinted {
    doc: Document,
    pages: Vec<print::PrintedPage>,
    date: String,
    time: String,
}

impl WtPrinted {
    fn new(s: &Session<ShellMetrics>) -> WtPrinted {
        let doc = s.document();
        // Date and time fields print the time of printing (P16).
        let (date, time) = (s.clock().date_text(s.language()), s.clock().time_text(s.language()));
        let pages = print::print(&doc, &printing(s.metrics(), &date, &time));
        WtPrinted { doc, pages, date, time }
    }

    /// The beginning of `wt_print_json`, without a bracket at its end.
    fn paper_json(&self) -> String {
        let paper = &self.doc.paper;
        let (width, height) = (paper.full_width().as_points(), paper.height.as_points());
        format!(r#"{{"paper":[{width},{height}],"scale":{}"#, paper.scale)
    }

    fn page_json(
        &self,
        k: usize,
        metrics: &dyn writethen_core::layout::Metrics,
        pictures: &mut Pictures,
    ) -> String {
        let (page, metrics) = (&self.pages[k], printing(metrics, &self.date, &self.time));
        let line = |l| {
            let pieces = print::pieces(&self.doc, page, l, &metrics);
            line_json(l.top, l.height, l.baseline, &pieces, pictures)
        };
        let lines: Vec<String> = page.lines.iter().map(line).collect();
        let boxes: Vec<String> = page.boxes.iter().map(cell_box_json).collect();
        format!(
            r#"{{"number":{},"rules":{},"lines":[{}],"boxes":[{}]}}"#,
            page.number,
            rects_json(&page.rules),
            lines.join(","),
            boxes.join(",")
        )
    }
}

/// The printed pages, to be asked for one by one; the document may change meanwhile. Free with
/// `wt_printed_free`.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_printed_new(session: *mut WtSession) -> *mut WtPrinted {
    unsafe { self::session(session) }
        .map_or(std::ptr::null_mut(), |s| Box::into_raw(Box::new(WtPrinted::new(s))))
}

/// `wt_print_json` with how many pages there are instead of them: `{"paper":[width,height],"scale":100,"count":1}`.
///
/// # Safety
/// `printed` must be from `wt_printed_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_printed_json(printed: *const WtPrinted) -> *mut c_char {
    unsafe { printed.as_ref() }.map_or(std::ptr::null_mut(), |p| {
        into_c(format!(r#"{},"count":{}}}"#, p.paper_json(), p.pages.len()))
    })
}

/// One of `wt_print_json`'s pages, counted from 0; null if there is none.
///
/// # Safety
/// `printed` must be from `wt_printed_new`, and `session` the live session it was made of.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_printed_page_json(
    printed: *const WtPrinted,
    session: *mut WtSession,
    page: u32,
) -> *mut c_char {
    let (Some(p), Some(WtSession(s, pictures, ..))) =
        (unsafe { printed.as_ref() }, unsafe { whole(session) })
    else {
        return std::ptr::null_mut();
    };
    let page = page as usize;
    if page >= p.pages.len() {
        return std::ptr::null_mut();
    }
    into_c(p.page_json(page, s.metrics(), pictures))
}

/// # Safety
/// `printed` must come from `wt_printed_new` and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_printed_free(printed: *mut WtPrinted) {
    if !printed.is_null() {
        drop(unsafe { Box::from_raw(printed) });
    }
}

fn view_json(
    view: &View,
    scroll: f64,
    kind: &str,
    alert: Option<&str>,
    palette: bool,
    pictures: &mut Pictures,
) -> String {
    let lines: Vec<String> = view.lines.iter().map(|l| view_line_json(l, pictures)).collect();
    let caret = view.caret.as_ref().map_or_else(|| "null".to_owned(), rect_json);
    let decorations: Vec<String> = view.decorations.iter().map(|l| view_line_json(l, pictures)).collect();
    let fills: Vec<String> = view
        .fills
        .iter()
        .map(|(r, c)| format!(r#"{{"rect":{},"color":[{},{},{}]}}"#, rect_json(r), c.red, c.green, c.blue))
        .collect();
    let bars: Vec<String> = view
        .bars
        .iter()
        .map(|b| {
            format!(
                r#"{{"rect":{},"footer":{},"even":{},"odd":{}}}"#,
                rect_json(&b.rect),
                b.footer,
                b.even,
                b.odd
            )
        })
        .collect();
    let alert = alert.map_or_else(|| "null".to_owned(), json_string);
    let chosen = view.chosen.as_ref().map_or_else(
        || "null".to_owned(),
        |c| {
            let handles = c.handles.iter().map(|(kind, r)| {
                let kind = match kind {
                    Handle::Right => "right",
                    Handle::Bottom => "bottom",
                    Handle::Corner => "corner",
                    Handle::Inside => "inside",
                };
                format!(r#"{{"kind":"{kind}","rect":{}}}"#, rect_json(r))
            });
            format!(
                r#"{{"frame":{},"handles":[{}]}}"#,
                rect_json(&c.frame),
                handles.collect::<Vec<_>>().join(",")
            )
        },
    );
    let guides: Vec<String> = view
        .guides
        .iter()
        .map(|guide| {
            let kind = match guide.kind {
                GuideKind::Edge => "edge",
                GuideKind::Band => "band",
                GuideKind::KeptFrom => "from",
                GuideKind::KeptTo => "to",
            };
            format!(r#"{{"kind":"{kind}","rect":{}}}"#, rect_json(&guide.rect))
        })
        .collect();
    format!(
        r#"{{"view":"{}","lines":[{}],"highlight":{},"caret":{},"pages":{},"decorations":[{}],"rules":{},"dotted":{},"guides":[{}],"bars":[{}],"fills":[{}],"columns":{},"chosen":{},"selected":{},"scroll":{},"alert":{},"palette":{}}}"#,
        kind,
        lines.join(","),
        rects_json(&view.highlight),
        caret,
        rects_json(&view.pages),
        decorations.join(","),
        rects_json(&view.rules),
        rects_json(&view.dotted),
        guides.join(","),
        bars.join(","),
        fills.join(","),
        rects_json(&view.columns),
        chosen,
        view.selected,
        scroll,
        alert,
        palette
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    extern "C" fn advance(_: *mut c_void, _: *const c_char, _: u16, style: u8, _: u32) -> f64 {
        if style & WT_BOLD != 0 { 8.0 } else { 7.0 }
    }

    /// Page Setup's Fractional Widths on: text is as wide as the shell's fonts are.
    fn as_wide_as_drawn(s: *mut WtSession) {
        let mut setup = unsafe { std::mem::zeroed() };
        unsafe { wt_page_setup(s, &mut setup) };
        setup.fractional = 1;
        assert_eq!(unsafe { wt_set_page_setup(s, &setup) }, 0);
    }

    /// Page Setup's Fractional Widths: off, text is as wide as in WriteNow and the shell hears how far apart
    /// to draw it, in the window and on paper; on, it is as wide as the shell's fonts are.
    #[test]
    fn fractional_widths() {
        let c = |s: &str| CString::new(s).unwrap();
        let s = wt_session_new(metrics());
        unsafe {
            wt_type(s, c("\u{1d11e} is a\tclef").as_ptr());
            let both = |s: *mut WtSession| [take(wt_view_json(s)), take(wt_print_json(s))];
            // The shell's Geneva has characters of 7 points, WriteNow's 12-point one of 2618 / 424.
            for json in both(s) {
                let spread = r#""words":[[0,0,-0.8255]]"#;
                assert_eq!(json.matches(spread).count(), 2, "{json}");
                assert_eq!(json.matches("words").count(), 2, "{json}");
            }
            as_wide_as_drawn(s);
            for json in both(s) {
                assert!(json.contains("clef") && !json.contains("words"), "{json}");
            }
            wt_session_free(s);
        }
    }

    extern "C" fn vertical(
        _: *mut c_void,
        _: *const c_char,
        size: u16,
        _: u8,
        ascent: *mut f64,
        descent: *mut f64,
    ) {
        unsafe {
            *ascent = f64::from(size);
            *descent = 3.0;
        }
    }

    /// As wide as its first character.
    extern "C" fn cluster_advance(
        context: *mut c_void,
        font: *const c_char,
        size: u16,
        style: u8,
        text: *const c_char,
    ) -> f64 {
        assert!(unsafe { CStr::from_ptr(text) }.to_str().unwrap().chars().count() > 1);
        advance(context, font, size, style, 0)
    }

    fn metrics() -> WtMetrics {
        WtMetrics { context: std::ptr::null_mut(), advance, vertical, cluster_advance: Some(cluster_advance) }
    }

    fn take(s: *mut c_char) -> String {
        let out = unsafe { CStr::from_ptr(s) }.to_str().unwrap().to_owned();
        unsafe { wt_string_free(s) };
        out
    }

    /// Revert to Saved while there are changes, then to the document as it was saved before (B1).
    #[test]
    fn a_new_document_after_the_default() {
        let c = |s: &str| CString::new(s).unwrap();
        let a = wt_session_new(metrics());
        unsafe {
            wt_type(a, c("Dear ,\rYours").as_ptr());
            for key in ["Up", "Home", "alt+Right"] {
                wt_key(a, c(key).as_ptr());
            }
            let mut len = 0;
            let bytes = wt_default_document(a, &mut len);
            assert!(wt_changed(a));
            let b = wt_session_new_from(bytes, len, metrics());
            assert_eq!((wt_changed(b), wt_revert_item(b)), (false, 0));
            wt_type(b, c("X").as_ptr());
            wt_type(a, c("X").as_ptr());
            let text = take(wt_export(b, 0));
            assert_eq!(text, take(wt_export(a, 0)), "typed where the insertion point was");
            assert!(!text.starts_with('X') && !text.ends_with('X'), "{text}");
            wt_saved(b);
            assert_eq!(wt_revert_item(b), 2);
            wt_revert(b);
            assert_eq!(take(wt_export(b, 0)), "Dear ,\nYours");
            assert!(wt_session_new_from(bytes, 20, metrics()).is_null());
            wt_bytes_free(bytes, len);
            wt_session_free(a);
            wt_session_free(b);
        }
    }

    /// Editing leaves traces that are no change, such as the list of the pages each header is for.
    #[test]
    fn what_is_put_back_by_hand_is_no_change() {
        let c = |s: &str| CString::new(s).unwrap();
        // Keys, and = before what is typed. Return answers the question before a marker is deleted.
        let ways = [
            "=x BackSpace",
            "Return BackSpace",
            "=x Return =y BackSpace BackSpace BackSpace",
            "shift+Left alt+x alt+v",
            "alt+shift+h alt+d BackSpace Return",
            "alt+shift+h =Top alt+d BackSpace Return",
            "alt+shift+f alt+d BackSpace Return",
            "alt+shift+n =Note alt+d BackSpace Return",
        ];
        for saved_before in [false, true] {
            for way in ways {
                unsafe {
                    let mut s = wt_session_new(metrics());
                    wt_type(s, c("One\rTwo").as_ptr());
                    if saved_before {
                        let mut len = 0;
                        let bytes = wt_save(s, &mut len);
                        wt_session_free(s);
                        s = wt_session_open(bytes, len, metrics());
                        wt_bytes_free(bytes, len);
                    } else {
                        wt_saved(s);
                    }
                    let steps: Vec<_> = way.split(' ').collect();
                    for (k, step) in steps.iter().enumerate() {
                        match step.strip_prefix('=') {
                            Some(text) => wt_type(s, c(text).as_ptr()),
                            None => assert_eq!(wt_key(s, c(step).as_ptr()), 0, "{step}"),
                        }
                        if k == 0 && !step.starts_with("shift") {
                            assert!(wt_changed(s), "{way}, begun");
                        }
                    }
                    assert_eq!(take(wt_export(s, 0)), "One\nTwo", "{way}");
                    assert!(!wt_changed(s), "{way}, {saved_before}");
                    wt_session_free(s);
                }
            }
        }
    }

    /// What is typed while the file is written is not in it.
    #[test]
    fn typing_goes_on_while_the_file_is_written() {
        let c = |s: &str| CString::new(s).unwrap();
        let a = wt_session_new(metrics());
        let text = || unsafe { take(wt_export(a, 0)) };
        unsafe {
            let mut len = 0;
            wt_type(a, c("One").as_ptr());
            wt_saving(a, true);
            wt_type(a, c(" two").as_ptr());
            // A copy for a crash may be made meanwhile.
            wt_bytes_free(wt_copy(a, &mut len), len);
            wt_type(a, c(" three").as_ptr());
            wt_saved(a);
            assert_eq!((wt_changed(a), wt_revert_item(a)), (true, 1));
            let copy = wt_copy(a, &mut len);
            assert!(!copy.is_null(), "it is another than the last copy");
            wt_bytes_free(copy, len);
            wt_type(a, c(" four").as_ptr());
            wt_key(a, c("alt+z").as_ptr());
            assert_eq!(
                (text().as_str(), wt_changed(a)),
                ("One", false),
                "one step for Undo, back to what was saved"
            );
            wt_key(a, c("alt+z").as_ptr());
            wt_revert(a);
            assert_eq!((text().as_str(), wt_revert_item(a)), ("One", 2));

            // It was not written: what is saved later is the document as it is then.
            wt_saving(a, true);
            wt_saving(a, false);
            wt_type(a, c("!").as_ptr());
            wt_saved(a);
            assert!(!wt_changed(a));
            wt_type(a, c("?").as_ptr());
            wt_revert(a);
            assert_eq!(text(), "One!");
            wt_session_free(a);
        }
    }

    #[test]
    fn a_copy_brings_a_document_back() {
        let c = |s: &str| CString::new(s).unwrap();
        let bytes = |f: unsafe extern "C" fn(*mut WtSession, *mut usize) -> *mut u8, s| unsafe {
            let mut len = 7;
            let at = f(s, &mut len);
            let bytes = (!at.is_null()).then(|| std::slice::from_raw_parts(at, len).to_vec());
            wt_bytes_free(at, len);
            bytes
        };
        let a = wt_session_new(metrics());
        unsafe {
            wt_type(a, c("One").as_ptr());
            wt_saved(a);
            let file = bytes(wt_save, a).unwrap();
            wt_type(a, c(" Two").as_ptr());
            let copy = bytes(wt_copy, a).unwrap();
            assert_eq!(copy, bytes(wt_save, a).unwrap());
            // Nothing new, also when only the insertion point has moved.
            assert_eq!(bytes(wt_copy, a), None);
            wt_key(a, c("Left").as_ptr());
            assert_eq!(bytes(wt_copy, a), None);
            assert!(wt_changed(a));
            wt_key(a, c("Right").as_ptr());
            wt_type(a, c("!").as_ptr());
            // In two parts, the second on another thread, when the document has gone on.
            let now = bytes(wt_save, a);
            let two = wt_copy_new(a) as usize;
            wt_type(a, c("?").as_ptr());
            let made = std::thread::spawn(move || {
                let (two, mut len) = (two as *mut WtCopy, 0);
                let at = wt_copy_bytes(two, &mut len);
                let bytes = std::slice::from_raw_parts(at, len).to_vec();
                wt_bytes_free(at, len);
                wt_copy_free(two);
                bytes
            });
            assert_eq!(Some(made.join().unwrap()), now);
            assert!(bytes(wt_copy, a).is_some());
            assert!(wt_copy_new(a).is_null());
            wt_session_free(a);

            // Without its file it stays changed until it is saved, and there is nothing to go back to.
            for text in ["", "One Two"] {
                let new = wt_session_new(metrics());
                wt_type(new, c(text).as_ptr());
                let copy = bytes(wt_save, new).unwrap();
                wt_session_free(new);
                let b = wt_session_open(copy.as_ptr(), copy.len(), metrics());
                assert!(!wt_changed(b));
                wt_brought_back(b, std::ptr::null(), 0);
                assert_eq!((wt_changed(b), wt_revert_item(b)), (true, 0));
                assert_eq!(take(wt_export(b, 0)), text);
                assert_eq!(bytes(wt_copy, b), None);
                wt_saved(b);
                assert!(!wt_changed(b));
                wt_session_free(b);
            }

            // With its file it is as it was.
            let b = wt_session_open(copy.as_ptr(), copy.len(), metrics());
            wt_brought_back(b, file.as_ptr(), file.len());
            assert_eq!((wt_changed(b), wt_revert_item(b)), (true, 1));
            assert_eq!(take(wt_undo_item(b)), "Can't Undo");
            for _ in " Two".chars() {
                assert!(wt_changed(b));
                wt_key(b, c("BackSpace").as_ptr());
            }
            assert_eq!((take(wt_export(b, 0)), wt_changed(b)), ("One".into(), false));
            wt_type(b, c(" Three").as_ptr());
            wt_revert(b);
            assert_eq!((take(wt_export(b, 0)), wt_changed(b)), ("One".into(), false));
            wt_session_free(b);
        }
    }

    /// The names of today's keys that the header tells of are known, in both habits.
    #[test]
    fn todays_keys() {
        let header = include_str!("../include/writethen.h");
        let table =
            header.split("What today's keys do").nth(1).unwrap().split("With something").next().unwrap();
        let names = table.lines().filter_map(|line| line.strip_prefix("     \"")?.split('"').next());
        let (deletes, moves): (Vec<&str>, Vec<&str>) = names.partition(|name| name.starts_with("delete"));
        assert_eq!((moves.len(), deletes.len()), (14, 5));
        let s = wt_session_new(metrics());
        let key = |name: &str| unsafe { wt_key(s, CString::new(name).unwrap().as_ptr()) };
        for today in [false, true] {
            unsafe { wt_set_habits(s, today) };
            for name in &moves {
                assert_eq!((key(name), key(&format!("shift+{name}"))), (0, 0), "{name}");
            }
            for name in &deletes {
                assert_eq!(key(name), 0, "{name}");
            }
        }
        assert_eq!(key("word-up"), -1);
        unsafe { wt_session_free(s) };
    }

    #[test]
    fn todays_habits_undo_many_steps() {
        let c = |s: &str| CString::new(s).unwrap();
        let a = wt_session_new(metrics());
        unsafe {
            let items = |a| (take(wt_undo_item(a)), take(wt_redo_item(a)));
            let text = |a| take(wt_export(a, 0));
            wt_type(a, c("One ").as_ptr());
            // The step of WriteNow's habits is the first of today's.
            wt_set_habits(a, true);
            assert_eq!(items(a), ("Undo Typing".into(), "Redo".into()));
            wt_type(a, c("two ").as_ptr());
            wt_saved(a);
            wt_type(a, c("three").as_ptr());
            assert!(wt_changed(a));
            // Back to what was saved it is unchanged, further on not, and the other way round.
            for (step, changed, now) in [
                (wt_undo as unsafe extern "C" fn(_), false, "One two "),
                (wt_undo, true, "One "),
                (wt_undo, true, ""),
                (wt_undo, true, ""),
                (wt_redo, true, "One "),
                (wt_redo, false, "One two "),
                (wt_redo, true, "One two three"),
                (wt_redo, true, "One two three"),
                (wt_undo, false, "One two "),
            ] {
                step(a);
                assert_eq!((text(a).as_str(), wt_changed(a)), (now, changed));
            }
            assert_eq!(items(a), ("Undo Typing".into(), "Redo Typing".into()));
            // Something else ends what could be redone.
            wt_type(a, c("3").as_ptr());
            assert_eq!(items(a), ("Undo Typing".into(), "Redo".into()));
            wt_revert(a);
            assert_eq!((text(a).as_str(), wt_changed(a)), ("One two ", false));
            wt_undo(a);
            assert_eq!((text(a).as_str(), wt_changed(a)), ("One two 3", true));
            wt_redo(a);
            assert_eq!((text(a).as_str(), wt_changed(a)), ("One two ", false));

            // Which cell is chosen makes no difference, but a word in it does.
            wt_insert_table(a, 1, 2, 2);
            wt_saved(a);
            wt_key(a, c("shift+Tab").as_ptr());
            assert!(!wt_changed(a));
            wt_type(a, c("cell").as_ptr());
            assert!(wt_changed(a));
            wt_undo(a);
            assert!(!wt_changed(a));
            // In WriteNow's habits the last step is left, which goes back and forth.
            wt_set_habits(a, false);
            assert_eq!(items(a), ("Undo Insert Table".into(), "Can't Redo".into()));
            wt_undo(a);
            assert_eq!(items(a), ("Redo Insert Table".into(), "Can't Redo".into()));
            wt_redo(a);
            assert_eq!(wt_chosen_cells(a), 0);
            wt_undo(a);
            assert!(!wt_changed(a));
            wt_session_free(a);
        }
    }

    #[test]
    fn revert_goes_back_a_step() {
        let c = |s: &str| CString::new(s).unwrap();
        let a = wt_session_new(metrics());
        unsafe {
            // Never saved: to the empty document, and back with Undo.
            assert_eq!(wt_revert_item(a), 0);
            wt_type(a, c("One").as_ptr());
            assert_eq!(wt_revert_item(a), 1);
            wt_revert(a);
            assert_eq!((take(wt_export(a, 0)), wt_revert_item(a)), (String::new(), 0));
            assert_eq!(wt_key(a, c("alt+z").as_ptr()), 0);
            // Not in today's habits: it says "saved", and nothing is.
            for (today, item) in [(true, 0), (false, 1)] {
                wt_set_habits(a, today);
                assert_eq!(wt_revert_item(a), item);
            }
            assert_eq!(take(wt_export(a, 0)), "One");
            wt_saved(a);
            assert_eq!(wt_revert_item(a), 2);
            wt_type(a, c(" Two").as_ptr());
            wt_saved(a);
            wt_type(a, c(" Three").as_ptr());
            assert_eq!(wt_revert_item(a), 1);
            wt_revert(a);
            assert_eq!(take(wt_export(a, 0)), "One Two");
            assert_eq!((wt_changed(a), wt_revert_item(a)), (false, 2));
            wt_revert(a);
            assert_eq!(take(wt_export(a, 0)), "One");
            assert_eq!((wt_changed(a), wt_revert_item(a)), (true, 1));
            assert_eq!(take(wt_undo_item(a)), "Undo Revert");
            wt_key(a, c("alt+z").as_ptr());
            assert_eq!(take(wt_export(a, 0)), "One Two");
            assert_eq!((wt_changed(a), wt_revert_item(a)), (false, 2));
            wt_key(a, c("alt+z").as_ptr());
            wt_revert(a);
            assert_eq!(take(wt_export(a, 0)), "One Two");
            wt_type(a, c("!").as_ptr());
            assert_eq!(take(wt_export(a, 0)), "One Two!");

            // The file holds only the document as it is.
            let mut len = 0;
            let bytes = wt_save(a, &mut len);
            let opened = wt_session_open(bytes, len, metrics());
            wt_bytes_free(bytes, len);
            assert_eq!(wt_revert_item(opened), 0);
            wt_session_free(opened);
            wt_session_free(a);
        }
    }

    /// WP1: the place goes with both kinds of file, and is no change to the document. A new document made
    /// after the default one takes the selection only.
    #[test]
    fn a_document_opens_where_it_was() {
        let c = |s: &str| CString::new(s).unwrap();
        let text = (1..=80).map(|n| format!("Line {n}")).collect::<Vec<_>>().join("\r");
        let a = wt_session_new(metrics());
        unsafe {
            wt_type(a, c(&text).as_ptr());
            wt_key(a, c("shift+Left").as_ptr());
            wt_saved(a);
            wt_set_scroll(a, 700.0);
            assert!(!wt_changed(a));
            type Save = unsafe extern "C" fn(*mut WtSession, *mut usize) -> *mut u8;
            type Open = unsafe extern "C" fn(*const u8, usize, WtMetrics) -> *mut WtSession;
            let files: [(Save, Open); 3] = [
                (wt_save, wt_session_open),
                (wt_save_older, wt_session_open),
                (wt_default_document, wt_session_new_from),
            ];
            let opened = files.map(|(save, open)| {
                let mut len = 0;
                let bytes = save(a, &mut len);
                let b = open(bytes, len, metrics());
                wt_bytes_free(bytes, len);
                let scroll = (*b).0.scroll;
                wt_type(b, c("!").as_ptr());
                let text = take(wt_export(b, 0));
                wt_session_free(b);
                (scroll, text)
            });
            let start = Session::new(ShellMetrics::new(metrics())).scroll;
            let at_the_end = format!("{}!", text.strip_suffix('0').unwrap()).replace('\r', "\n");
            let at_the_start = format!("!{text}").replace('\r', "\n");
            assert_eq!(opened, [(700.0, at_the_end.clone()), (700.0, at_the_start), (start, at_the_end)]);
            wt_session_free(a);
        }
    }

    /// What was made of a file of another kind has yet to be saved. Closed at once it asks for that in WriteNow's
    /// habits alone: nothing of it would be lost.
    #[test]
    fn made_of_a_file_of_another_kind() {
        let c = |s: &str| CString::new(s).unwrap();
        let text = |s| unsafe { take(wt_export(s, 0)) };
        unsafe {
            let a = wt_session_new(metrics());
            wt_type(a, c("One").as_ptr());
            let rtf = take(wt_export(a, 2));
            let files = [wt_save_older, wt_save_macwrite, wt_save_docx].map(|save| {
                let mut len = 0;
                let at = save(a, &mut len);
                let bytes = std::slice::from_raw_parts(at, len).to_vec();
                wt_bytes_free(at, len);
                bytes
            });
            wt_session_free(a);
            let [older, macwrite, docx] = &files;
            let made = [older, macwrite].map(|file| wt_session_open(file.as_ptr(), file.len(), metrics()));
            let rich = [rtf.as_bytes(), docx].map(|file| wt_rich_new(file.as_ptr(), file.len()));
            for s in made.into_iter().chain(rich.map(|r| wt_rich_open(r, metrics()))) {
                assert_eq!((wt_changed(s), wt_revert_item(s)), (true, 0));
                wt_type(s, c("Two ").as_ptr());
                assert_eq!((wt_changed(s), wt_revert_item(s)), (true, 1));
                wt_revert(s);
                assert_eq!((text(s).as_str(), wt_changed(s)), ("One", true), "what it began as");
                wt_set_habits(s, true);
                assert_eq!((wt_changed(s), wt_revert_item(s)), (false, 0));
                wt_type(s, c("Two ").as_ptr());
                assert_eq!((wt_changed(s), wt_revert_item(s)), (true, 0), "nothing was saved");
                wt_key(s, c("alt+z").as_ptr());
                assert_eq!((text(s).as_str(), wt_changed(s)), ("One", false));
                wt_saved(s);
                wt_type(s, c("Two ").as_ptr());
                assert_eq!((wt_changed(s), wt_revert_item(s)), (true, 1));
                wt_session_free(s);
            }
            rich.into_iter().for_each(|r| wt_rich_free(r));
        }
    }

    /// A document keeps that Show Markers, Show Invisibles and Hide Graphics are on, and a new one has them from the
    /// default document (MK9, DD1 view). They are no change to a document. The format of WriteNow 2.2 has no place for
    /// the last one.
    #[test]
    fn what_is_shown_is_kept() {
        unsafe {
            let s = wt_session_new(metrics());
            wt_type(s, c"a b".as_ptr());
            wt_saved(s);
            let mut len = 0;
            let shows = |s: *mut _| [wt_markers(s, 1), wt_invisibles(s, 1), wt_graphics_hidden(s, 1)];
            let switches: [unsafe extern "C" fn(*mut WtSession, i32) -> bool; 3] =
                [wt_markers, wt_invisibles, wt_graphics_hidden];
            for (n, on) in [
                (0, [true, false, false]),
                (1, [true, true, false]),
                (2, [true; 3]),
                (0, [false, true, true]),
            ] {
                switches[n](s, 0);
                assert_eq!((shows(s), wt_changed(s)), (on, false));
                for older in [false, true] {
                    let save = if older { wt_save_older } else { wt_save };
                    let bytes = save(s, &mut len);
                    let back = wt_session_open(bytes, len, metrics());
                    let on = [on[0], on[1], on[2] && !older];
                    assert_eq!((shows(back), take(wt_export(back, 0)).as_str()), (on, "a b"));
                    wt_session_free(back);
                    wt_bytes_free(bytes, len);
                }
                let default = wt_default_document(s, &mut len);
                let new = wt_session_new_from(default, len, metrics());
                assert_eq!(shows(new), on);
                wt_session_free(new);
                wt_bytes_free(default, len);
            }
            wt_session_free(s);
        }
    }

    /// A text file's words are put in a new document, and in WriteNow's habits that is what it goes back to: an empty
    /// one (B2 text, text-early).
    #[test]
    fn made_of_a_text_file() {
        let c = |s: &str| CString::new(s).unwrap();
        let state = |s| unsafe { (take(wt_export(s, 0)), wt_changed(s), wt_revert_item(s)) };
        let is = |text: &str, changed, item| (text.to_owned(), changed, item);
        unsafe {
            let a = wt_session_new(metrics());
            wt_type(a, c("Default").as_ptr());
            let mut len = 0;
            let default = wt_default_document(a, &mut len);
            wt_session_free(a);
            for s in [
                wt_session_open_text(c("One\nTwo").as_ptr(), 0, c("NL").as_ptr(), metrics()),
                wt_session_open_text_like(default, len, c("One\nTwo").as_ptr(), 0, metrics()),
            ] {
                // In today's habits all of it is in the file.
                wt_set_habits(s, true);
                assert_eq!(state(s), is("One\nTwo", false, 0));
                wt_set_habits(s, false);
                assert_eq!(state(s), is("One\nTwo", true, 1), "at once");
                let mut before = std::mem::zeroed();
                wt_page_setup(s, &mut before);
                wt_type(s, c("New ").as_ptr());
                assert_eq!(state(s), is("New One\nTwo", true, 1));
                wt_revert(s);
                assert_eq!(state(s), is("", false, 0));
                let mut after = std::mem::zeroed();
                wt_page_setup(s, &mut after);
                assert_eq!(
                    (after.paper_width, after.paper_height),
                    (before.paper_width, before.paper_height)
                );
                wt_key(s, c("alt+z").as_ptr());
                assert_eq!(state(s), is("New One\nTwo", true, 1));
                wt_saved(s);
                assert_eq!(state(s), is("New One\nTwo", false, 2));
                wt_session_free(s);
            }
            wt_bytes_free(default, len);
        }
    }

    /// A copy as MacWrite opens as a new document, and the document itself has not been saved.
    #[test]
    fn saving_as_macwrite() {
        let c = |s: &str| CString::new(s).unwrap();
        let a = wt_session_new(metrics());
        unsafe {
            wt_type(a, c("One\rTwo").as_ptr());
            let mut len = 0;
            let bytes = wt_save_macwrite(a, &mut len);
            assert!(wt_is_older(bytes, len) && wt_changed(a) && wt_copy_said(a).is_null());
            let opened = wt_session_open(bytes, len, metrics());
            wt_bytes_free(bytes, len);
            assert_eq!(take(wt_export(opened, 0)), "One\nTwo");
            wt_session_free(opened);
            wt_type(a, c(&"\r".repeat(4100)).as_ptr());
            assert!(wt_save_macwrite(a, &mut len).is_null());
            assert!(take(wt_copy_said(a)).starts_with("This document is too long for MacWrite, "));
            wt_session_free(a);
        }
    }

    #[test]
    fn paragraph_space() {
        let s = wt_session_new(metrics());
        let key = |k: &str| unsafe { wt_key(s, CString::new(k).unwrap().as_ptr()) };
        unsafe {
            let there = || take(wt_paragraph_space_json(s));
            wt_type(s, CString::new("One\rTwo").unwrap().as_ptr());
            assert_eq!(there(), r#"{"above":0,"below":0,"none":false}"#);
            wt_set_paragraph_space(s, 6.5, -1.0, -1);
            assert_eq!(there(), r#"{"above":6.5,"below":0,"none":false}"#);
            key("alt+a");
            assert_eq!(there(), r#"{"above":null,"below":0,"none":false}"#);
            wt_set_paragraph_space(s, -1.0, 9999.0, 1);
            assert_eq!(there(), r#"{"above":null,"below":1584,"none":true}"#);
            assert_eq!(take(wt_undo_item(s)), "Undo Ruler Change");
            wt_undo(s);
            // Nothing at all is no step.
            wt_set_paragraph_space(s, -1.0, -1.0, -1);
            assert_eq!(there(), r#"{"above":null,"below":0,"none":false}"#);
            assert_eq!(take(wt_undo_item(s)), "Redo Ruler Change");
            wt_set_paragraph_space(s, f64::NAN, f64::INFINITY, 0);
            assert_eq!(there(), r#"{"above":null,"below":1584,"none":false}"#);
            wt_session_free(s);
        }
    }

    #[test]
    fn copying_to_another_document() {
        let c = |s: &str| CString::new(s).unwrap();
        let (a, b) = (wt_session_new(metrics()), wt_session_new(metrics()));
        unsafe {
            assert!(!wt_changed(a) && wt_clipboard_text(a, 0).is_null());
            [a, b].into_iter().for_each(as_wide_as_drawn);
            wt_type(a, c("One\rTwo").as_ptr());
            wt_key(a, c("alt+a").as_ptr());
            wt_style(a, 1);
            wt_key(a, c("alt+c").as_ptr());
            assert!(wt_changed(a));
            wt_saved(a);
            assert!(!wt_changed(a));
            assert_eq!(take(wt_clipboard_text(a, 0)), "One\nTwo");
            assert_eq!(take(wt_export(a, 0)), "One\nTwo");
            assert!(take(wt_export(a, 2)).starts_with("{\\rtf1"));
            assert!(take(wt_clipboard_text(a, 1)).starts_with("{\\rtf1"));
            let mut len = 0;
            let bytes = wt_clipboard(a, &mut len);
            assert!(!wt_set_clipboard(b, bytes, 3));
            assert!(wt_set_clipboard(b, bytes, len));
            wt_bytes_free(bytes, len);
            wt_key(b, c("alt+v").as_ptr());
            let view = take(wt_view_json(b));
            assert!(view.contains(r#""text":"One","font":"Geneva","size":12,"style":1,"#), "{view}");
            assert_eq!(take(wt_undo_item(b)), "Undo Paste");
            // Text alone takes the format and the ruler it comes in.
            wt_ruler_align(a, 2, 0);
            wt_set_clipboard_text(a, c("x\r\ny\u{e001}\u{7}").as_ptr());
            wt_key(a, c("alt+v").as_ptr());
            let view = take(wt_view_json(a));
            assert!(view.contains(r#""text":"x","font":"Geneva","size":12,"style":1,"#), "{view}");
            assert!(view.contains(r#""text":"y","#), "{view}");
            assert!(take(wt_format_json(a)).contains(r#""alignment":2"#));
            wt_session_free(a);
            wt_session_free(b);
        }
    }

    /// The accent chosen for a letter that is there, where a character of several units stands before it.
    #[test]
    fn typing_over_a_letter() {
        let s = wt_session_new(metrics());
        unsafe {
            for text in ["👍🏽 ", "caf", "e"] {
                wt_type(s, CString::new(text).unwrap().as_ptr());
            }
            wt_type_over(s, 8, 9, c"é".as_ptr());
            wt_type(s, c"s".as_ptr());
            let read = take(wt_reading_json(s));
            assert!(read.starts_with(r#"{"text":"👍🏽 cafés","start":10,"end":10,"#), "{read}");
            let rect = take(wt_read_rect_json(s, 7, 8));
            let sides: Vec<f64> =
                rect.split([':', ',', '}']).filter_map(|side| side.trim().parse().ok()).collect();
            let [x, y, width, height] = sides[..] else { panic!("{rect}") };
            assert_eq!(wt_read_point(s, x + width / 2.0, y + height / 2.0), 7);
            assert_eq!(wt_read_point(s, x + 200.0, y), -1);
            wt_type_over(s, 7, 10, c"".as_ptr());
            assert!(take(wt_reading_json(s)).starts_with(r#"{"text":"👍🏽 ca","start":7,"#));
            wt_session_free(s);
        }
    }

    /// Headers show on the pages in the window, wherever it is scrolled; Home goes to the top.
    #[test]
    fn scrolling() {
        let s = wt_session_new(metrics());
        let key = |k: &str| unsafe { wt_key(s, CString::new(k).unwrap().as_ptr()) };
        let headers = || {
            let json = take(unsafe { wt_view_json(s) });
            json.split(r#""decorations":["#).nth(1).unwrap().matches("Top of page").count()
        };
        unsafe {
            key("alt+shift+h");
            wt_type(s, CString::new("Top of page").unwrap().as_ptr());
            wt_show_view(s, 0);
            for _ in 0..4 {
                wt_insert(s, 2);
            }
            wt_set_window_height(s, 400.0, 0.0);
            wt_set_scroll(s, 0.0);
            assert_eq!(headers(), 1);
            wt_set_scroll(s, 802.0 * 3.0 - 200.0);
            assert_eq!(headers(), 2);
            key("Home");
            assert!(take(wt_view_json(s)).contains(r#""scroll":0,"#));
            wt_session_free(s);
        }
    }

    #[test]
    fn markers_and_inserts() {
        let s = wt_session_new(metrics());
        unsafe {
            wt_set_clock(s, 2026, 12, 23, 7, 27);
            let text = CString::new("On ").unwrap();
            wt_type(s, text.as_ptr());
            wt_insert(s, 4);
            assert_eq!(wt_date_time(s, 2), 3);
            assert_eq!(wt_date_time(s, 5), 2);
            wt_type(s, text.as_ptr());
            wt_insert(s, 4);
            wt_date_time(s, 1);
            wt_date_time(s, 5);
            assert!(!wt_markers(s, 1));
            assert!(wt_markers(s, 0));
        }
        let json = unsafe { CString::from_raw(wt_view_json(s)) }.into_string().unwrap();
        assert!(json.contains(r#""text":"On 7:27 AMOn Wed, Dec 23, 2026""#), "{json}");
        assert!(json.contains(r#""icons":[]"#), "{json}");
        unsafe {
            assert_eq!([0, 1].map(|time| take(wt_date_text(s, time))), ["Wed, Dec 23, 2026", "7:27 AM"]);
            wt_insert_dated(s, c" 7:27\u{202f}AM".as_ptr());
            assert!(take(wt_view_json(s)).contains("2026 7:27 AM"));
            assert_eq!(take(wt_undo_item(s)), "Undo Insert");
            wt_key(s, c"alt+z".as_ptr());
            wt_date_time(s, 4);
            wt_insert(s, 4);
            wt_date_time(s, 5);
        }
        let json = unsafe { CString::from_raw(wt_view_json(s)) }.into_string().unwrap();
        assert!(json.contains(r#""icons":[{"marker":"date","x":"#), "{json}");
        unsafe { wt_invisibles(s, 0) };
        let json = unsafe { CString::from_raw(wt_view_json(s)) }.into_string().unwrap();
        assert!(json.contains(r#""invisibles":[{"kind":"space","x":"#), "{json}");
        assert!(json.contains(r#"{"kind":"paragraph","x":"#), "{json}");
        unsafe { wt_session_free(s) };
    }

    /// A row that grows with the times in it, when they are longer, is nothing that the user must save (T24).
    #[test]
    fn a_longer_time_in_a_table_is_no_change() {
        let c = |s: &str| CString::new(s).unwrap();
        let height = |s: *mut WtSession| {
            let doc = unsafe { &*s }.0.document();
            doc.body.paragraphs.iter().find_map(|p| p.table_before.as_ref()).expect("a table").height()
        };
        let mut grown = 0;
        for letters in 1..40 {
            unsafe {
                let s = wt_session_new(metrics());
                wt_set_clock(s, 2026, 12, 23, 7, 27);
                wt_insert_table(s, 1, 3, 1);
                wt_type(s, c(&format!("\u{e012}\u{e012}{}", "n".repeat(letters))).as_ptr());
                let typed = height(s);
                let mut len = 0;
                let bytes = wt_save(s, &mut len);
                wt_session_free(s);
                let s = wt_session_open(bytes, len, metrics());
                wt_bytes_free(bytes, len);
                // Before it is told what time it is, it takes no other for that.
                let saved = height(s);
                assert_eq!(saved, typed, "{letters}");
                wt_set_clock(s, 2026, 12, 23, 7, 28);
                assert_eq!((height(s), wt_changed(s)), (saved, false), "{letters}");
                wt_set_clock(s, 2026, 12, 23, 10, 28);
                grown += usize::from(height(s) > saved);
                assert!(!wt_changed(s), "{letters}");
                // What the user has changed stays changed.
                wt_type(s, c("a").as_ptr());
                wt_set_clock(s, 2026, 12, 23, 7, 29);
                wt_set_clock(s, 2026, 12, 23, 10, 29);
                assert!(wt_changed(s), "{letters}");
                wt_session_free(s);
            }
        }
        assert!(grown > 0);
    }

    #[test]
    fn styles_json_lists_the_submenu() {
        let s = wt_session_new(metrics());
        let json = unsafe { CString::from_raw(wt_styles_json(s)) }.into_string().unwrap();
        assert!(json.starts_with(r#"{"paragraph":[{"number":1,"name":"Body Style","depth":0,"checked":true,"key":null},{"number":3,"name":"Footer Style","depth":1,"checked":false,"key":null}"#), "{json}");
        assert!(
            json.ends_with(
                r#""character":[{"number":0,"name":"No Character Style","checked":true,"key":null}],"bar":null,"dialog":null,"list":null}"#
            ),
            "{json}"
        );
        let keys = unsafe { CString::from_raw(wt_style_keys_json(s)) }.into_string().unwrap();
        assert!(keys.starts_with(r#"[{"key":0,"label":"None"},null,{"key":53,"label":"⌘5"}"#), "{keys}");
        assert!(keys.contains(r#"{"key":83,"label":"⇧⌘S"}"#), "{keys}");
        unsafe { wt_set_habits(s, true) };
        let today = unsafe { CString::from_raw(wt_style_keys_json(s)) }.into_string().unwrap();
        assert!(today.contains(r#"{"key":83,"label":"⇧⌘S","from":"Save As"}"#), "{today}");
        unsafe { wt_set_habits(s, false) };
        unsafe {
            wt_paragraph_style(s, 0);
            let name = CString::new("Aardvark").unwrap();
            wt_type(s, name.as_ptr());
            wt_style_dialog_choose(s, 53, -1, -1);
            let key = CString::new("Return").unwrap();
            wt_key(s, key.as_ptr());
        }
        let json = unsafe { CString::from_raw(wt_styles_json(s)) }.into_string().unwrap();
        assert!(
            json.starts_with(
                r#"{"paragraph":[{"number":8,"name":"Aardvark","depth":0,"checked":true,"key":{"key":53,"label":"⌘5"}}"#
            ),
            "{json}"
        );
        assert!(
            json.ends_with(r#""bar":{"paragraph":"Aardvark","character":""},"dialog":null,"list":null}"#),
            "{json}"
        );
        unsafe {
            wt_character_style(s, -1);
            let key = CString::new("Return").unwrap();
            wt_key(s, key.as_ptr());
        }
        let json = unsafe { CString::from_raw(wt_styles_json(s)) }.into_string().unwrap();
        assert!(
            json.contains(r#"{"number":9,"name":"Character Style-1","checked":true,"key":null}"#),
            "{json}"
        );
        assert!(
            json.ends_with(
                r#""bar":{"paragraph":"Aardvark","character":"Character Style-1"},"dialog":null,"list":null}"#
            ),
            "{json}"
        );
        // Edit/Delete Style…: Header Style's dialog, its Size box checked, Size ▸ 18 (ES4 size18).
        unsafe { wt_edit_delete_style(s) };
        let json = unsafe { CString::from_raw(wt_styles_json(s)) }.into_string().unwrap();
        assert!(json.contains(r#""list":{"rows":[{"number":8,"name":"Aardvark","depth":0},{"number":1,"name":"Body Style","depth":0},{"number":3,"name":"Footer Style","depth":1}"#), "{json}");
        assert!(
            json.contains(r#"null,{"number":9,"name":"Character Style-1","depth":0},null,{"number":5"#),
            "{json}"
        );
        assert!(json.contains(r#""selected":8,"deletable":true,"definition":["Font = Geneva","#), "{json}");
        unsafe {
            wt_style_list(s, 0, 2);
            wt_style_list(s, 2, 0);
        }
        let json = unsafe { CString::from_raw(wt_styles_json(s)) }.into_string().unwrap();
        assert!(json.contains(r#""dialog":{"kind":"paragraph","name":"Header Style","selected":false,"editing":true,"number":2,"fixed":true,"affects":[false,false,false,false,false,false,false,false,true,false,false],"key":0,"next":0,"based_on":1,"bases":[8, 1, 3, 4, 7],"transparent":false,"marker":false,"definition":["Based on: Body Style","  with the following changes:",null,"Alignment = Center"]},"list":null"#), "{json}");
        unsafe {
            // WriteNow's own style keeps its name, but gets another base; not itself.
            wt_style_dialog_name(s, c"Other".as_ptr());
            wt_style_dialog_choose(s, -1, -1, 3);
            wt_style_dialog_choose(s, -1, -1, 2);
            wt_style_affects(s, 1);
            let key = CString::new("Return").unwrap();
            wt_key(s, key.as_ptr());
            wt_edit_delete_style(s);
            wt_style_list(s, 0, 2);
        }
        let json = unsafe { take(wt_styles_json(s)) };
        assert!(
            json.contains(r#""selected":2,"deletable":false,"definition":["Based on: Footer Style","  with"#),
            "{json}"
        );
        unsafe { wt_session_free(s) };
    }

    #[test]
    fn type_view_save_open() {
        let s = wt_session_new(metrics());
        unsafe {
            wt_type(s, c"Hello \"world\"".as_ptr());
            assert_eq!(wt_key(s, c"shift+Left".as_ptr()), 0);
            assert_eq!(wt_key(s, c"NoSuchKey".as_ptr()), -1);
            assert_eq!(take(wt_undo_item(s)), "Undo Typing");
            let json = take(wt_view_json(s));
            // The first line lies the header (65) and the Page Wrap Factor (24) down the page.
            assert!(json.starts_with(r#"{"view":"document","lines":[{"top":89,"#), "{json}");
            assert!(
                json.ends_with(r#""pages":[{"x":0,"y":0,"width":612,"height":792}],"decorations":[],"rules":[],"dotted":[],"guides":[],"bars":[],"fills":[],"columns":[],"chosen":null,"selected":true,"scroll":85,"alert":null,"palette":false}"#),
                "{json}"
            );
            // Smart quotes turn the straight ones curly.
            assert!(json.contains("Hello \u{201c}world\u{201d}"), "{json}");
            assert!(json.contains(r#""caret":null"#), "{json}");
            assert!(json.contains(r#""highlight":[{"x":"#), "{json}");
            wt_key(s, c"alt+a".as_ptr());
            wt_font(s, c"Times".as_ptr());
            wt_size(s, 18);
            assert_eq!(wt_style(s, 1), 0);
            assert_eq!(wt_style(s, 99), -1);
            wt_color(s, 0xaaaa, 0, 0);
            let json = take(wt_view_json(s));
            assert!(json.contains(r#""font":"Times","size":18,"style":1,"color":[43690,0,0]"#), "{json}");
            assert_eq!(take(wt_undo_item(s)), "Undo Style Change");
            let printed = take(wt_print_json(s));
            assert!(
                printed.starts_with(
                    r#"{"paper":[612,792],"scale":100,"pages":[{"number":1,"rules":[],"lines":["#
                ),
                "{printed}"
            );
            // The same pages one by one, as they were.
            let pages = wt_printed_new(s);
            wt_type(s, c"more".as_ptr());
            assert_eq!(take(wt_printed_json(pages)), r#"{"paper":[612,792],"scale":100,"count":1}"#);
            let page = take(wt_printed_page_json(pages, s, 0));
            assert_eq!(printed, format!(r#"{{"paper":[612,792],"scale":100,"pages":[{page}]}}"#));
            assert!(wt_printed_page_json(pages, s, 1).is_null());
            wt_printed_free(pages);
            wt_undo(s);
            let mut len = 0;
            let bytes = wt_save(s, &mut len);
            assert!(len > 0);
            let reopened = wt_session_open(bytes, len, metrics());
            assert!(!reopened.is_null());
            let again = take(wt_view_json(reopened));
            assert!(again.contains("Hello \u{201c}world\u{201d}"), "{again}");
            wt_bytes_free(bytes, len);
            wt_session_free(reopened);
            wt_session_free(s);
            assert!(wt_session_open(c"not a document".as_ptr().cast(), 14, metrics()).is_null());
        }
    }

    #[test]
    fn click_and_extend() {
        let s = wt_session_new(metrics());
        as_wide_as_drawn(s);
        unsafe {
            wt_type(s, c"abcdef".as_ptr());
            let json = take(wt_view_json(s));
            let x0: f64 = json.split(r#""x":"#).nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
            wt_click(s, x0 + 7.0, 89.0 + 5.0, 1);
            wt_extend(s, x0 + 21.0, 89.0 + 5.0);
            let json = take(wt_view_json(s));
            assert!(
                json.contains(&format!(r#""highlight":[{{"x":{},"y":89,"width":14,"#, x0 + 7.0)),
                "{json}"
            );
            wt_session_free(s);
        }
    }

    /// Count… for the document and for a selection, and Clear.
    #[test]
    fn counting() {
        let s = wt_session_new(metrics());
        unsafe {
            wt_type(s, c"well-known fact".as_ptr());
            assert_eq!(
                take(wt_count_json(s)),
                r#"{"of":"document","words":3,"characters":16,"paragraphs":1,"characters_per_word":"4.33","words_per_paragraph":"3"}"#
            );
            assert_eq!(wt_key(s, c"shift+Left".as_ptr()), 0);
            assert_eq!(
                take(wt_count_json(s)),
                r#"{"of":"selection","words":1,"characters":1,"paragraphs":0,"characters_per_word":"1","words_per_paragraph":"n/a"}"#
            );
            wt_clear(s);
            assert!(take(wt_count_json(s)).contains(r#""characters":15"#));
            wt_session_free(s);
        }
    }

    #[test]
    fn finding_and_case() {
        let s = wt_session_new(metrics());
        let null = std::ptr::null();
        unsafe {
            wt_type(s, c"one two one".as_ptr());
            wt_find(s, c"one".as_ptr(), c"three".as_ptr(), 1, 1);
            assert_eq!(take(wt_find_json(s)), r#"{"find":"one","replace":"three","options":1}"#);
            wt_find(s, null, null, -1, 3);
            wt_change_case(s, 2);
            assert!(take(wt_view_json(s)).contains("ONE"), "the last one found is chosen");
            wt_find(s, c"nowhere".as_ptr(), null, 0, 1);
            assert!(take(wt_view_json(s)).contains(r#""alert":"Text not found."#));
            wt_session_free(s);
        }
    }

    #[test]
    fn a_file_of_another_program() {
        unsafe {
            let told =
                |data: &[u8], to| wt_told_of_file(c"a \"b\".png".as_ptr(), data.as_ptr(), data.len(), to);
            assert!(told(b"Dear Ann", 0).is_null());
            let picture = take(told(b"\x89PNG\0", 0));
            assert!(picture.starts_with(r#"["“a \"b\".png” is a picture.","To put it"#), "{picture}");
            assert!(take(told(b"\x89PNG\0", 1)).contains("JPEG"));
            assert!(take(told(b"\x89PNG\0", 2)).ends_with(r#",""]"#));
        }
    }

    #[test]
    fn the_text_of_a_file() {
        let text = |data: &[u8]| unsafe { wt_text_of_file(data.as_ptr(), data.len()) };
        assert_eq!(take(text(b"Jos\xe9\r\n")), "José\r\n");
        assert!(text(b"a\0b").is_null());
        assert_eq!(take(unsafe { wt_text_of_file(std::ptr::null(), 0) }), "");
    }

    #[test]
    fn the_lines_of_a_text() {
        let told = |text: &CStr| take(unsafe { wt_line_breaks_json(text.as_ptr()) });
        assert_eq!(told(c"a\nb"), r#"{"byHand":false,"likely":false,"samples":[["a","b"],["a b"]]}"#);
        let two = c"The first line of a \"note\", which goes on in\nthe second.";
        assert!(
            told(two).starts_with(r#"{"byHand":null,"likely":true,"samples":[["The first"#),
            "{}",
            told(two)
        );
    }

    #[test]
    fn regions() {
        unsafe {
            let paper = |s: *mut WtSession| {
                let mut w = WtPageSetup::default();
                wt_page_setup(s, &mut w);
                let own = wt_default_document(s, &mut 0) as *const u8;
                assert!(!own.is_null());
                wt_session_free(s);
                (w.paper_width, w.paper_height)
            };
            assert_eq!(paper(wt_session_new_for(c"US".as_ptr(), metrics())), (612.0, 792.0));
            assert_eq!(paper(wt_session_new_for(std::ptr::null(), metrics())), (612.0, 792.0));
            assert_eq!(paper(wt_session_new_for(c"NL".as_ptr(), metrics())), (595.0, 842.0));
            assert_eq!(
                paper(wt_session_open_text(c"One".as_ptr(), 0, c"NL".as_ptr(), metrics())),
                (595.0, 842.0)
            );
            let default = wt_session_new_for(c"NL".as_ptr(), metrics());
            let mut len = 0;
            let bytes = wt_default_document(default, &mut len);
            let like = wt_session_open_text_like(bytes, len, c"One".as_ptr(), 0, metrics());
            assert!(take(wt_reading_json(like)).contains("One"));
            assert_eq!(paper(like), (595.0, 842.0));
            assert!(wt_session_open_text_like(bytes, 3, c"One".as_ptr(), 0, metrics()).is_null());
            wt_session_free(default);
            assert!(wt_region_has_centimetres(c"CA".as_ptr()));
            assert!(!wt_region_has_centimetres(c"US".as_ptr()));
            assert_eq!(wt_typed_number(c"2,5".as_ptr()), 2.5);
            assert!(wt_typed_number(c"1.234,5".as_ptr()).is_nan());
        }
    }

    #[test]
    fn page_setup() {
        let s = wt_session_new(metrics());
        unsafe {
            let mut w = WtPageSetup::default();
            wt_page_setup(s, &mut w);
            let sizes = (w.paper_width, w.paper_height, w.header, w.footer, w.wrap);
            assert_eq!(sizes, (612.0, 792.0, 65.0, 65.0, 24.0));
            assert_eq!((w.scale, w.columns, w.first_page, w.auto_notes), (100, 1, 1, 1));
            let changed = WtPageSetup { binding_left: 36.0, binding_right: 18.0, alternate: 1, ..w };
            assert_eq!(wt_set_page_setup(s, &changed), 0);
            assert!(take(wt_view_json(s)).contains("narrower"));
            wt_page_setup(s, &mut w);
            assert_eq!(w, changed);
            // Heights only change with Set Header/Footer Height, and go back without it.
            let fixed = WtPageSetup { header: 108.0, footer: 36.0, ..w };
            for (on, header) in [(0, 65.0), (1, 108.0), (0, 65.0)] {
                assert_eq!(wt_set_page_setup(s, &WtPageSetup { fixed_bands: on, ..fixed }), 0);
                wt_page_setup(s, &mut w);
                assert_eq!(w.header, header);
            }
            assert_eq!(wt_set_page_setup(s, &WtPageSetup { wrap: 5.0, ..w }), -1);
            assert_eq!(wt_set_page_setup(s, &WtPageSetup { paper_width: f64::NAN, ..w }), -1);
            wt_session_free(s);
        }
    }

    /// Text to Table and Table to Text, and what the Format menu offers before and after.
    #[test]
    fn text_and_tables() {
        let s = wt_session_new(metrics());
        unsafe {
            assert_eq!(wt_table_item(s), 1);
            wt_type(s, c"a\tb\rc".as_ptr());
            assert_eq!(wt_key(s, c"alt+a".as_ptr()), 0);
            assert_eq!(wt_table_item(s), 2);
            wt_text_to_table(s, 1);
            assert_eq!((wt_table_item(s), wt_chosen_cells(s)), (3, 4));
            assert_eq!(take(wt_undo_item(s)), "Undo Text to Table");
            wt_table_to_text(s);
            assert_eq!(wt_table_item(s), 2);
            assert_eq!(take(wt_undo_item(s)), "Undo Table to Text");
            wt_session_free(s);
        }
    }

    /// A right click on a wrong word, on a picture and on a header.
    #[test]
    fn right_click() {
        unsafe {
            let s = wt_session_new(metrics());
            wt_type(s, c"The quikc fox".as_ptr());
            assert_eq!(take(wt_guesses_json(s)), "[]");
            let words = wt_words_new(c"the\nquick\nfox".as_ptr());
            wt_set_words(s, words);
            assert_eq!(wt_point_at(s, 72.0 + 50.0, 90.0), 0);
            assert_eq!(take(wt_guesses_json(s)), r#"["quick"]"#);
            wt_put_guess(s, c"quick".as_ptr());
            assert_eq!(take(wt_export(s, 0)), "The quick fox");
            assert!(!wt_original_size(s, 0), "no picture is chosen");
            assert_eq!(wt_point_at(s, 100.0, 10.0), 0);
            wt_key(s, c"alt+shift+h".as_ptr());
            wt_show_view(s, 0);
            assert_eq!(wt_point_at(s, 100.0, 10.0), 1);
            wt_session_free(s);
            wt_words_free(words);
        }
    }

    /// The Check Spelling window: a word found, its guess put in, one learned for another session.
    #[test]
    fn spelling() {
        unsafe {
            assert_eq!(wt_words_count(c"the\nquick\nfox".as_ptr()), 3);
            assert_eq!(wt_words_count(c"the quick\nfox".as_ptr()), 0);
            let words = wt_words_new(c"the\nquick\nfox".as_ptr());
            let s = wt_session_new(metrics());
            wt_set_words(s, words);
            wt_type(s, c"The quikc fox zork".as_ptr());
            wt_spelling(s, 0);
            wt_spelling(s, 1);
            let shown = r#"{"open":true,"next":true,"began":false,"check_after_replace":true,"guesses":["quick"],"dimmed":0,"message":""}"#;
            assert_eq!(take(wt_spelling_json(s)), shown);
            wt_use_guess(s, 0);
            assert!(
                take(wt_spelling_json(s)).ends_with(r#""guesses":[],"dimmed":0,"message":"No guesses."}"#)
            );
            wt_spelling(s, 3);
            assert!(
                take(wt_spelling_json(s)).ends_with(r#""message":"No more misspelled words were found."}"#)
            );
            let learned = wt_learned_words(s);
            let other = wt_session_new(metrics());
            wt_set_learned_words(other, learned);
            assert_eq!(take(learned), "zork\n");
            assert_eq!(take(wt_learned_words(other)), "zork\n");
            wt_words_free(words);
            wt_session_free(s);
            wt_session_free(other);
        }
    }

    /// A list for another language beside the first, once a paragraph calls for it.
    #[test]
    fn spelling_in_two_languages() {
        unsafe {
            let lists = [c"the\nquick\nfox\ncold", c"#language nl\nhet\nsnelle\nbruine\nkoude"]
                .map(|list| wt_words_new(list.as_ptr()));
            let s = wt_session_new(metrics());
            wt_set_words(s, lists[0]);
            wt_type(s, c"the quick fox\nhet snelle bruine coude".as_ptr());
            assert_eq!([false, true].map(|anywhere| wt_in_another_language(s, anywhere)), [1, 1]);
            wt_key(s, c"alt+Up".as_ptr());
            assert_eq!([false, true].map(|anywhere| wt_in_another_language(s, anywhere)), [0, 1]);
            wt_add_words(s, lists[1]);
            assert_eq!(wt_in_another_language(s, true), 0);
            wt_spelling(s, 1);
            assert!(take(wt_spelling_json(s)).contains(r#""guesses":["koude"]"#));
            wt_add_words(s, std::ptr::null());
            assert_eq!(wt_in_another_language(std::ptr::null_mut(), true), 0);
            wt_session_free(s);
            for list in lists {
                wt_words_free(list);
            }
        }
    }

    /// A document and a text file put in the text, and a text file opened.
    #[test]
    fn documents_put_in() {
        let text = |s: *mut WtSession| {
            let doc = unsafe { &*s }.0.document();
            doc.body.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n")
        };
        unsafe {
            let source = wt_session_open_text(c"Two\nlines".as_ptr(), 0, std::ptr::null(), metrics());
            assert_eq!(text(source), "Two\nlines");
            let mut len = 0;
            let bytes = wt_save(source, &mut len);
            let s = wt_session_new(metrics());
            wt_type(s, c"One ".as_ptr());
            assert_eq!(wt_insert_document(s, bytes, len), 0);
            assert_eq!(text(s), "One Two\nlines");
            assert_eq!(take(wt_undo_item(s)), "Undo Insert");
            assert_eq!(wt_insert_document(s, c"no document".as_ptr().cast(), 11), -1);
            wt_insert_text(s, c" broken\nby hand".as_ptr(), 1);
            assert_eq!(text(s), "One Two\nlines broken by hand");
            wt_bytes_free(bytes, len);
            wt_session_free(source);
            wt_session_free(s);
        }
    }

    /// A document of Word opened, put in the text and written, and what is told of it.
    #[test]
    fn docx_files() {
        let docx = include_bytes!("../../core/tests/files/edited.docx");
        let told = "WriteThen left out 2 comments, the text that was marked as deleted and 1 picture that it cannot show.";
        let words = "The garden\nDear Ann, the new seeds are in.\nBeans\t12\nPeas\t30\n[Picture: The plan]\n";
        unsafe {
            assert!(wt_rich_new(docx.as_ptr(), 10).is_null());
            let r = wt_rich_new(docx.as_ptr(), docx.len());
            assert!(wt_rich_said(r).is_null());
            let mut len = 0;
            let file = |r| {
                let mut len = 0;
                let image = wt_rich_image(r, 0, &mut len);
                (!image.is_null()).then(|| std::slice::from_raw_parts(image, len).to_vec())
            };
            let image = file(r).unwrap();
            assert!(image.starts_with(b"\x89PNG"));
            assert!(wt_rich_image(r, 1, &mut len).is_null());
            wt_rich_set_image(r, 0, [90; 4 * 4 * 8].as_ptr(), 4, 8);
            let opened = wt_rich_open(r, metrics());
            assert!(wt_changed(opened));
            assert_eq!(take(wt_export(opened, 0)) + "\n", words);
            assert_eq!(take(wt_rich_said(r)), told);
            let s = wt_session_new(metrics());
            wt_type(s, c"One ".as_ptr());
            wt_rich_insert(r, s);
            assert!(take(wt_export(s, 0)).starts_with("One The garden\nDear Ann, the new seeds are in.\n"));
            wt_rich_free(r);

            // What is written has the picture for Word if it came from a file, and otherwise only if the shell gave a
            // PNG file of it.
            let written = |s| {
                let mut len = 0;
                let bytes = wt_save_docx(s, &mut len);
                let copy = std::slice::from_raw_parts(bytes, len).to_vec();
                wt_bytes_free(bytes, len);
                copy
            };
            let copy = written(opened);
            assert!(wt_copy_said(opened).is_null() && wt_changed(opened));
            let r = wt_rich_new(copy.as_ptr(), copy.len());
            assert_eq!(file(r), Some(image));
            wt_rich_free(r);
            written(s);
            assert_eq!(
                take(wt_copy_said(s)),
                "Word cannot show 1 picture in the copy. WriteThen still shows it."
            );
            assert_eq!(take(wt_pictures_json(s, 1)), r#"{"ids":[1],"alone":null}"#);
            wt_picture_png(s, 1, b"\x89PNG".as_ptr(), 4);
            let copy = written(s);
            assert!(wt_copy_said(s).is_null() && wt_changed(s));
            let r = wt_rich_new(copy.as_ptr(), copy.len());
            assert_eq!(file(r), None, "it has the picture as it was");
            let words = format!("One {words}");
            let back = wt_rich_open(r, metrics());
            assert_eq!(take(wt_export(back, 0)) + "\n", words);
            assert_eq!((*back).0.document().pictures().len(), 1);
            assert!(wt_rich_said(r).is_null());
            // The clipboard has RTF only.
            wt_rich_set_clipboard(r, s, std::ptr::null());
            assert!(wt_clipboard_text(s, 0).is_null());
            assert!(wt_import_styles(s, docx.as_ptr(), docx.len()));
            assert!(take(wt_styles_json(s)).contains("Heading 1"));
            assert_eq!(take(wt_field_names(docx.as_ptr(), docx.len())), r#"["the garden"]"#);
            wt_rich_free(r);
            [opened, s, back].into_iter().for_each(|s| wt_session_free(s));
        }
    }

    /// A .docx that is the document's own file: what is asked before it is saved there, once, and after a crash too.
    #[test]
    fn word_documents_saved_in_their_place() {
        let docx = include_bytes!("../../core/tests/files/edited.docx");
        let lost = |s, replaces| {
            let said = unsafe { wt_docx_lost(s, replaces) };
            (!said.is_null()).then(|| take(said))
        };
        unsafe {
            let save = |s| {
                let mut len = 0;
                let bytes = wt_save_docx(s, &mut len);
                let copy = std::slice::from_raw_parts(bytes, len).to_vec();
                wt_bytes_free(bytes, len);
                copy
            };
            let r = wt_rich_new(docx.as_ptr(), docx.len());
            wt_rich_set_image(r, 0, [90; 4 * 4 * 8].as_ptr(), 4, 8);
            let s = wt_rich_open(r, metrics());
            assert_eq!(wt_revert_item(s), 0);
            wt_own_docx(s);
            wt_set_habits(s, false);
            assert!(!wt_changed(s), "it is what its file has, in both habits");
            wt_set_habits(s, true);
            wt_type(s, c"x".as_ptr());
            wt_insert_image(s, [60; 4 * 4 * 8].as_ptr(), 4, 8, 4, 8);
            assert!(wt_changed(s));
            assert_eq!(wt_revert_item(s), 1);
            save(s);
            const COMMENTS: &str = "2 comments, the tracked changes and 1 picture that it cannot show";
            let whole = lost(s, true).expect("nobody gave the PNG file");
            assert!(whole.ends_with(" and 1 picture, which Word cannot show"), "{whole}");
            assert_eq!(lost(s, false).as_deref(), Some("1 picture, which Word cannot show"));
            assert_eq!(take(wt_pictures_json(s, 1)), r#"{"ids":[1, 2],"alone":null}"#);
            wt_picture_png(s, 1, b"\x89PNG".as_ptr(), 4);
            save(s);
            assert_eq!((lost(s, true).as_deref(), lost(s, false)), (Some(COMMENTS), None));

            // The copy for a crash knows it, and what it goes back to.
            let mut len = 0;
            let copy = wt_copy(s, &mut len);
            let back = wt_session_open(copy, len, metrics());
            wt_bytes_free(copy, len);
            wt_rich_brought_back(r, back);
            wt_set_habits(back, true);
            assert!(wt_changed(back));
            save(back);
            assert_eq!(lost(back, true).unwrap(), whole);
            wt_revert(back);
            assert!(take(wt_export(back, 0)).starts_with("The garden"));

            // Another place for it asks nothing of what the file keeps, and does not make Save silent.
            wt_docx_agreed(s, false);
            assert_eq!(lost(s, true).as_deref(), Some(COMMENTS));
            wt_docx_agreed(s, true);
            assert_eq!(lost(s, true), None);
            let file = save(s);
            wt_saved_docx(s);
            assert!(!wt_changed(s));
            // Only what is new is asked about from then on.
            let mut setup = WtPageSetup::default();
            wt_page_setup(s, &mut setup);
            wt_set_page_setup(s, &WtPageSetup { wrap: 30.0, ..setup });
            save(s);
            assert_eq!(lost(s, true).as_deref(), Some("settings that only WriteThen has"));
            wt_docx_agreed(s, true);
            wt_saved_docx(s);
            save(s);
            assert_eq!(lost(s, true), None);
            // A file of WriteThen's own has them, so the next .docx loses them again.
            wt_saved(s);
            save(s);
            assert_eq!(lost(s, false).as_deref(), Some("settings that only WriteThen has"));

            // What it wrote has nothing to lose.
            let again = wt_rich_new(file.as_ptr(), file.len());
            let own = wt_rich_open(again, metrics());
            wt_own_docx(own);
            take(wt_pictures_json(own, 1));
            wt_picture_png(own, 1, b"\x89PNG".as_ptr(), 4);
            save(own);
            assert_eq!(lost(own, true), None);
            [r, again].into_iter().for_each(|r| wt_rich_free(r));
            [s, back, own].into_iter().for_each(|s| wt_session_free(s));
        }
    }

    /// RTF opened, put in the text and pasted, with a picture that the shell decodes.
    #[test]
    fn rtf_files() {
        let text = |s: *mut WtSession| {
            let doc = unsafe { &*s }.0.document();
            doc.body.paragraphs.iter().map(|p| p.text()).collect::<Vec<_>>().join("\n")
        };
        let rtf = b"{\\rtf1\\ansi{\\fonttbl{\\f0 Times;}}\\pard caf\\'e9 {\\b bold}{\\pict\\pngblip 0102}\\par two\\par}";
        unsafe {
            assert!(wt_rich_new(c"{rt".as_ptr().cast(), 3).is_null());
            assert!(wt_rich_new(std::ptr::null(), 0).is_null());
            let r = wt_rich_new(rtf.as_ptr(), rtf.len());
            let mut len = 0;
            let image = wt_rich_image(r, 0, &mut len);
            assert_eq!(std::slice::from_raw_parts(image, len), [1, 2]);
            assert!(wt_rich_image(r, 1, &mut len).is_null());
            let bare = wt_rich_open(r, metrics());
            assert_eq!(text(bare), "café bold\ntwo");
            assert!(wt_changed(bare));

            wt_rich_set_image(r, 0, [90; 4 * 4 * 8].as_ptr(), 4, 8);
            wt_rich_set_image(r, 1, [90; 4].as_ptr(), 1, 1);
            let whole = wt_rich_open(r, metrics());
            assert_eq!(text(whole), "café bold\u{e003}\ntwo");

            let s = wt_session_new(metrics());
            wt_type(s, c"One ".as_ptr());
            wt_rich_insert(r, s);
            assert_eq!(text(s), "One café bold\u{e003}\ntwo");
            assert_eq!(take(wt_undo_item(s)), "Undo Insert");
            for (copied, pasted) in [(c"two", "two"), (c"two\r\n", "two\n")] {
                let s = wt_session_new(metrics());
                wt_rich_set_clipboard(r, s, copied.as_ptr());
                wt_key(s, c"alt+v".as_ptr());
                assert_eq!(text(s), format!("café bold\u{e003}\n{pasted}"));
                assert_eq!((*s).0.document().body.paragraphs[0].format_at(1).font, "Times");
                wt_session_free(s);
            }
            wt_rich_free(r);
            [bare, whole, s].into_iter().for_each(|s| wt_session_free(s));
        }
    }

    /// A table through the FFI: inserted, the palette shown and every cell drawn chosen; a
    /// row added; the removal of a whole row asking first; the colour on the chosen cells.
    #[test]
    fn tables() {
        let s = wt_session_new(metrics());
        unsafe {
            wt_insert_table(s, 1, 2, 2);
            let json = take(wt_view_json(s));
            assert!(json.ends_with(r#""palette":true}"#), "{json}");
            let highlight =
                json.split(r#""highlight":["#).nth(1).unwrap().split(r#"],"caret""#).next().unwrap();
            assert_eq!(highlight.matches(r#"{"x""#).count(), 4, "{json}");
            // Every cell is chosen: without their rows nothing would be left.
            assert_eq!(wt_table_tool(s, 4), 0);
            let json = take(wt_view_json(s));
            assert!(json.contains(r#""alert":"This operation will delete the entire table"#), "{json}");
            assert_eq!([wt_table_border(s, 0), wt_table_border(s, 4), wt_table_border(s, 9)], [1, 1, -1]);
            assert_eq!(wt_key(s, c"alt+period".as_ptr()), 0);
            // As many rows more as are chosen, the new ones chosen: typing goes into the first.
            assert_eq!(wt_table_tool(s, 2), 0);
            assert_eq!(wt_chosen_cells(s), 4);
            wt_type(s, c"x".as_ptr());
            wt_table_fill(s, 0x4444, 0, 0);
            let json = take(wt_view_json(s));
            assert!(json.contains(r#""color":[17476,0,0]"#), "{json}");
            let palette = |cells| take(wt_palette_json(s, cells));
            assert!(
                palette(true).starts_with(r#"{"colors":[{"color":[0,0,0],"name":"Black"},{"color":[65535,"#)
            );
            assert!(palette(true).ends_with(r#""now":{"color":[17476,0,0],"name":"Darkest Red"}}"#));
            assert!(palette(false).ends_with(r#""now":{"color":[0,0,0],"name":"Black"}}"#));
            // A double line on the left of the chosen cell, the fifth.
            assert_eq!(wt_chosen_cells(s), 1);
            wt_table_borders(s, [-1, -1, -1, 5, -1, -1].as_ptr());
            let json = take(wt_print_json(s));
            // The first are the page's, above its notes.
            let fifth = json.split(r#""rules":["#).nth(6).unwrap().split(']').next().unwrap();
            assert_eq!(fifth.matches(r#"{"x""#).count(), 5, "{json}");
            let mut len = 0;
            let bytes = wt_save(s, &mut len);
            let data = std::slice::from_raw_parts(bytes, len).to_vec();
            wt_bytes_free(bytes, len);
            let doc = writethen_core::wn::read(&data).unwrap();
            let table = doc.body.paragraphs.iter().find_map(|p| p.table_before.as_deref()).unwrap();
            assert_eq!(table.cells.len(), 8);
            assert_eq!(table.cells[4].format.borders[3], [5, 0]);
            wt_session_free(s);
        }
    }

    #[test]
    fn merging() {
        unsafe {
            let letter = wt_session_open_text(
                c"«DATA people»«ASK Word =?Which»«Word» «Name»«Street»".as_ptr(),
                0,
                std::ptr::null(),
                metrics(),
            );
            let data = wt_session_open_text(
                c"Name\tCity\nAnn\tParis\nBob\tRome".as_ptr(),
                0,
                std::ptr::null(),
                metrics(),
            );
            let mut len = 0;
            let bytes = wt_save(data, &mut len);
            assert_eq!(take(wt_field_names(bytes, len)), r#"["name","city"]"#);
            assert_eq!(take(wt_field_names_text(c"\"A \"\"b\"\"\",,c".as_ptr(), 0)), r#"["a \"b\"","c"]"#);
            assert!(wt_field_names([1, 2, 3].as_ptr(), 3).is_null());
            let rtf = b"{\\rtf1 Name\\tab City\\par Ann\\tab Paris\\par}";
            assert_eq!(take(wt_field_names(rtf.as_ptr(), rtf.len())), r#"["name","city"]"#);
            assert!(wt_merge_new(letter, 2, 1, metrics()).is_null());
            let merge = wt_merge_new(letter, 2, -1, metrics());
            assert_eq!(take(wt_merge_step(merge)), r#"{"kind":"document","name":"people","data":true}"#);
            assert!(wt_merge_document(merge, bytes, len));
            assert_eq!(take(wt_merge_step(merge)), r#"{"kind":"ask","message":"Which","before":""}"#);
            wt_merge_answer(merge, c"Dear".as_ptr());
            let problem = r#"{"kind":"problem","message":"Merge error:  Unrecognized field name.  It may be misspelled."}"#;
            assert_eq!(take(wt_merge_step(merge)), problem);
            assert_eq!(take(wt_merge_step(merge)), r#"{"kind":"done"}"#);
            let merged = wt_merge_finish(merge);
            assert!(wt_changed(merged));
            let want =
                "Dear Bob«Street *** Merge error:  Unrecognized field name.  It may be misspelled. *** »";
            assert_eq!(take(wt_export(merged, 0)), want);
            // B2 merge, merge-early: they are typed in an empty document, as it were.
            assert_eq!(wt_revert_item(merged), 1);
            wt_revert(merged);
            let state = (take(wt_export(merged, 0)), wt_changed(merged), wt_revert_item(merged));
            assert_eq!(state, (String::new(), false, 0));
            wt_key(merged, c"alt+z".as_ptr());
            assert_eq!((take(wt_export(merged, 0)).as_str(), wt_changed(merged)), (want, true));
            let merge = wt_merge_new(letter, -1, -1, metrics());
            take(wt_merge_step(merge));
            wt_merge_text(merge, c"Name\nCy".as_ptr(), 0);
            wt_insert_data_command(data, c"more".as_ptr());
            wt_insert_merge_text(data, c"«name»".as_ptr());
            wt_insert_data_command(data, c"others".as_ptr());
            assert!(take(wt_export(data, 0)).starts_with("«DATA others»«name»Name\tCity"));
            assert_eq!(take(wt_undo_item(data)), "Undo Replace");
            assert_eq!(take(wt_data_command(data)), "others");
            assert!(wt_data_command(merged).is_null());
            wt_merge_free(merge);
            wt_bytes_free(bytes, len);
            [letter, data, merged].into_iter().for_each(|s| wt_session_free(s));
        }
    }

    /// The rows of a merged letter have room for the times in them.
    #[test]
    fn merging_letters_with_times_in_tables() {
        let heights = |s: *mut WtSession| -> Vec<f64> {
            let doc = unsafe { &*s }.0.document();
            doc.body.paragraphs.iter().filter_map(|p| p.table_before.as_ref()).map(|t| t.height()).collect()
        };
        let mut high = 0;
        for letters in 1..30 {
            unsafe {
                let letter = wt_session_new(metrics());
                wt_set_clock(letter, 2026, 12, 23, 10, 28);
                wt_type(letter, c"«DATA people»".as_ptr());
                wt_insert_table(letter, 1, 3, 1);
                let text = CString::new(format!("\u{e012}\u{e012}{}«Name»", "n".repeat(letters))).unwrap();
                wt_type(letter, text.as_ptr());
                let merge = wt_merge_new(letter, -1, -1, metrics());
                take(wt_merge_step(merge));
                wt_merge_text(merge, c"Name\nnnnnnnnnnnnnnn".as_ptr(), 0);
                assert_eq!(take(wt_merge_step(merge)), r#"{"kind":"done"}"#);
                let merged = wt_merge_finish(merge);
                let made = heights(merged);
                wt_set_clock(merged, 2026, 12, 23, 10, 28);
                assert_eq!(heights(merged), made, "{letters}");
                high += usize::from(made[0] == 38.0);
                [letter, merged].into_iter().for_each(|s| wt_session_free(s));
            }
        }
        assert!(high > 0);
    }

    /// A picture with a text: Symbol's a is an alpha, and each word its own piece when the spaces are wider.
    #[test]
    fn text_in_a_picture() {
        let mut pict = vec![0, 0, 0, 0, 0, 0, 0, 40, 0, 90, 0x11, 1];
        // Underlined text in Symbol 10, 3 points more for each space, twice as wide, at 30 down and 20 across.
        pict.extend([3, 0, 23, 0x0d, 0, 10, 4, 4, 6, 0, 3, 0, 0, 0x10, 0, 1, 0, 2, 0, 1, 0, 1]);
        pict.extend([0x28, 0, 30, 0, 20, 3, b'a', b' ', b'b', 0x33, 0, 25, 0, 0, 0, 35, 0, 50, 0xff]);
        unsafe {
            let s = wt_session_new(metrics());
            assert_eq!(wt_insert_pict(s, pict.as_ptr(), pict.len()), 0);
            take(wt_view_json(s));
            let picture = take(wt_picture_json(s, 1));
            let look = r##""font":"Symbol","size":10,"style":4,"color":[0,0,0],"vertical":0,"underline":1,"strike":false"##;
            let (first, second) = (
                format!(r#"{{"x":0,"text":"α ","width":17,{look}}}"#),
                format!(r#"{{"x":17,"text":"β","width":7,{look}}}"#),
            );
            let text = format!(
                r#"{{"text":{{"x":20,"y":30,"across":2,"down":1,"inverts":false,"clip":null,"pieces":[{first},{second}]}}}}"#
            );
            assert_eq!(
                picture,
                format!(
                    r#"{{"width":90,"height":40,"density":4,"layers":[{{"paint":[0, 25, 50, 10]}},{text},{{"invert":[0, 25, 50, 10]}}]}}"#
                )
            );
            wt_session_free(s);
        }
    }

    #[test]
    fn pictures_as_png() {
        unsafe {
            let s = wt_session_new(metrics());
            // Four pixels to the point.
            let rgba: Vec<u8> = (0..4 * 20 * 8).map(|i| if i % 4 == 3 { 255 } else { i as u8 }).collect();
            assert_eq!(wt_insert_image(s, rgba.as_ptr(), 20, 8, 5, 2), 0);
            assert_eq!(take(wt_pictures_json(s, 1)), r#"{"ids":[1],"alone":null}"#);
            assert_eq!(
                take(wt_picture_json(s, 1)),
                r#"{"width":5,"height":2,"density":4,"layers":[{"paint":[0, 0, 5, 2]}]}"#
            );
            let (mut width, mut height) = (0, 0);
            let pixels = wt_picture_pixels(s, 1, 0, &mut width, &mut height);
            assert_eq!((width, height), (20, 8));
            assert_eq!(std::slice::from_raw_parts(pixels, 4 * 20 * 8), rgba, "its own pixels");
            wt_bytes_free(pixels, 4 * 20 * 8);
            assert_eq!(take(wt_pictures_json(s, 0)), r#"{"ids":[],"alone":null}"#);
            let key = |key: &CStr| wt_key(s, key.as_ptr());
            key(c"alt+a");
            key(c"alt+c");
            let alone = r#"{"id":1,"frame":[-2.0, 0.0, 0.0, 5.0],"picture":[-2.0, 0.0, 0.0, 5.0]}"#;
            assert_eq!(take(wt_pictures_json(s, 0)), format!(r#"{{"ids":[1],"alone":{alone}}}"#));
            // What is no PNG file is not taken for one.
            assert!(wt_clipboard_rtfd_json(s).is_null());
            wt_picture_png(s, 1, rgba.as_ptr(), 40);
            assert!(!take(wt_clipboard_text(s, 1)).contains("pngblip"));
            let png = b"\x89PNG\r\n\x1a\n\0\0\0\x0dIHDR\0\0\0\x14\0\0\0\x08";
            wt_picture_png(s, 1, png.as_ptr(), png.len());
            let forms = "{\\*\\shppict{\\pict\\pngblip\\picw20\\pich8\\picwgoal100\\pichgoal40\n\
                 89504e470d0a1a0a0000000d494844520000001400000008}}{\\nonshppict{\\pict\\macpict\\picw5\\pich2\\picwgoal100";
            for rtf in [take(wt_clipboard_text(s, 1)), take(wt_export(s, 2))] {
                assert!(rtf.contains(forms), "{rtf}");
            }
            key(c"Right");
            wt_type(s, c"x".as_ptr());
            key(c"alt+a");
            key(c"alt+c");
            assert_eq!(take(wt_pictures_json(s, 0)), r#"{"ids":[1],"alone":null}"#);
            // For macOS each of them is a file beside the text.
            let rtfd = take(wt_clipboard_rtfd_json(s));
            assert!(rtfd.contains(r"\\NeXTGraphic Picture 1.png \\width100 \\height40\u000a}"), "{rtfd}");
            assert!(
                rtfd.ends_with(&format!(r#""files":[{alone}]}}"#)) && !rtfd.contains("macpict"),
                "{rtfd}"
            );
            wt_session_free(s);
        }
    }

    #[test]
    fn pictures_and_lines() {
        unsafe {
            let s = wt_session_new(metrics());
            as_wide_as_drawn(s);
            wt_type(s, c"Alpha ".as_ptr());
            let rgba: Vec<u8> = (0..4 * 20 * 10).map(|i| if i % 4 == 3 { 255 } else { 40 }).collect();
            assert_eq!(wt_insert_image(s, rgba.as_ptr(), 20, 10, 100, 50), 0);
            assert_eq!(wt_insert_image(s, rgba.as_ptr(), 0, 10, 100, 50), -1);
            assert_eq!(wt_insert_pict(s, rgba.as_ptr(), rgba.len()), -1);
            let view = take(wt_view_json(s));
            let graphic =
                r#""graphic":{"id":1,"frame":[-50.0, 0.0, 0.0, 100.0],"picture":[-50.0, 0.0, 0.0, 100.0]}"#;
            assert!(view.contains(graphic), "{view}");
            assert!(view.contains(r#""chosen":null"#));
            let (mut width, mut height) = (0, 0);
            assert!(wt_picture_pixels(s, 1, 0, &mut width, &mut height).is_null());
            assert_eq!(
                take(wt_picture_json(s, 1)),
                r#"{"width":100,"height":50,"density":1,"layers":[{"paint":[0, 0, 100, 50]}]}"#
            );
            let pixels = wt_picture_pixels(s, 1, 0, &mut width, &mut height);
            assert_eq!((width, height), (100, 50));
            assert_eq!(std::slice::from_raw_parts(pixels, 4), [40, 40, 40, 255]);
            wt_bytes_free(pixels, 4 * 100 * 50);
            assert!(wt_picture_pixels(s, 1, 0, &mut width, &mut height).is_null());
            assert!(wt_picture_pixels(s, 1, 1, &mut width, &mut height).is_null());
            assert!(wt_picture_json(s, 2).is_null() && wt_picture_json(s, 0).is_null());

            // A double click chooses it, and its corner makes it half as large.
            let x = 72.0 + 6.0 * 7.0;
            wt_click(s, x + 30.0, 65.0 + 30.0, 2);
            let view = take(wt_view_json(s));
            assert!(view.contains(r#"{"kind":"corner","rect":"#), "{view}");
            let at = view.find(r#""chosen":{"frame":{"x":"#).unwrap();
            let frame: Vec<f64> = view[at + 19..]
                .split([',', '}'])
                .take(4)
                .map(|f| f.rsplit(':').next().unwrap().parse().unwrap())
                .collect();
            assert_eq!((frame[0], frame[2], frame[3]), (x, 100.0, 50.0));
            let corner = (frame[0] + 96.0, frame[1] + 46.0);
            wt_click(s, corner.0, corner.1, 1);
            wt_extend(s, corner.0 - 50.0, corner.1 - 25.0);
            // During the drag only the frame changes, and the handles are gone.
            let view = take(wt_view_json(s));
            assert!(view.contains(r#""id":1,"frame":[-50.0, 0.0, 0.0, 100.0]"#), "{view}");
            assert!(view.contains(r#""width":50,"height":25},"handles":[]}"#), "{view}");
            wt_release(s);
            let view = take(wt_view_json(s));
            assert!(view.contains(r#""id":1,"frame":[-25.0, 0.0, 0.0, 50.0]"#), "{view}");
            assert_eq!(take(wt_undo_item(s)), "Undo Scaling");
            // Its middle, now at another height: the picture moves within its frame.
            let frame = &view[view.find(r#""chosen":{"frame":{"x":"#).unwrap()..];
            let y: f64 = frame.split(r#""y":"#).nth(1).unwrap().split(',').next().unwrap().parse().unwrap();
            wt_click(s, x + 5.0, y + 5.0, 1);
            wt_extend(s, x + 15.0, y + 5.0);
            wt_release(s);
            assert_eq!(take(wt_undo_item(s)), "Undo Picture Positioning");

            assert_eq!(wt_insert_line(s, -1, 0), 1);
            wt_key(s, c"Right".as_ptr());
            assert_eq!(wt_insert_line(s, 7, 3), 7 + 3 * 256);
            assert!(take(wt_view_json(s)).contains(r#""id":2,"frame":[-"#));
            let line = wt_line_image(7, 3, 60, &mut width, &mut height);
            assert_eq!(width, 60);
            wt_bytes_free(line, (4 * width * height) as usize);
            assert!(!wt_graphics_hidden(s, 1) && wt_graphics_hidden(s, 0) && wt_graphics_hidden(s, 1));
            wt_session_free(s);
        }
    }
}
