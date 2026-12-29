//! File ▸ Merge… and the Merge Helper: the calls around the core's `merge` module.

use crate::metrics::ShellMetrics;
use crate::{WtMetrics, WtSession, into_c, json_string, start, text, text_document};
use std::ffi::c_char;
use writethen_core::document::Document;
use writethen_core::format::CharFormat;
use writethen_core::layout::{Metrics, Widths};
use writethen_core::macwrite;
use writethen_core::merge::{Data, Merge, Step};
use writethen_core::session::Session;

/// A merge under way, with the letter's text measurement, which knows what its dates show, and the name of the document it waits for.
pub struct WtMerge(Merge, Widths<ShellMetrics>, String);

/// Merge…: starts merging the session's document with the records `from` to `to` of the data
/// document it names, counted from 1 (-1: none given, from the first or to the last). Null when
/// the last comes before the first: WriteNow does nothing then.
///
/// # Safety
/// `letter` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_new(
    letter: *mut WtSession,
    from: i32,
    to: i32,
    metrics: WtMetrics,
) -> *mut WtMerge {
    let Some(letter) = (unsafe { crate::session(letter) }) else { return std::ptr::null_mut() };
    let number = |n: i32| usize::try_from(n).ok();
    let Some(mut merge) = Merge::new(letter.document(), number(from), number(to)) else {
        return std::ptr::null_mut();
    };
    (merge.language, merge.habits) = (letter.language(), letter.habits());
    let metrics = letter.metrics().of(ShellMetrics::new(metrics));
    Box::into_raw(Box::new(WtMerge(merge, metrics, String::new())))
}

/// Goes on until the merge is done or needs something, as JSON: {"kind":"document","name":"…",
/// "data":true} asks for a document by the name in a DATA (or, with false, INCLUDE) command, to
/// give with wt_merge_document or wt_merge_text; {"kind":"ask","message":"…","before":"…"} for
/// an answer, with the one before it, to give with wt_merge_answer; {"kind":"problem",
/// "message":"…"} is an error in the letter, after which the merge can go on;
/// {"kind":"done"} comes last.
///
/// # Safety
/// `merge` must be a live merge.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_step(merge: *mut WtMerge) -> *mut c_char {
    let Some(WtMerge(merge, metrics, wanted)) = (unsafe { merge.as_mut() }) else {
        return std::ptr::null_mut();
    };
    into_c(match merge.step(metrics) {
        Step::Done => r#"{"kind":"done"}"#.to_owned(),
        Step::Document { name, data } => {
            *wanted = name;
            format!(r#"{{"kind":"document","name":{},"data":{data}}}"#, json_string(wanted))
        }
        Step::Ask { message, before } => {
            format!(
                r#"{{"kind":"ask","message":{},"before":{}}}"#,
                json_string(&message),
                json_string(&before)
            )
        }
        Step::Problem(problem) => {
            format!(
                r#"{{"kind":"problem","message":{}}}"#,
                json_string(&merge.language.say(problem.message(), ""))
            )
        }
    })
}

/// The document the last step asked for, as the bytes of a WriteNow, MacWrite or Word document or of an RTF
/// file, whose PNG and JPEG pictures are left out; null if there is none. False if they cannot be read,
/// which counts as none.
///
/// # Safety
/// `merge` must be a live merge and `data` null or point at `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_document(merge: *mut WtMerge, data: *const u8, len: usize) -> bool {
    let Some(WtMerge(merge, metrics, wanted)) = (unsafe { merge.as_mut() }) else { return false };
    let document = unsafe { read(data, len, metrics) };
    let good = document.is_some();
    merge.provide(wanted, document);
    good
}

/// The same with a text file, as wt_session_open_text takes it.
///
/// # Safety
/// `merge` must be a live merge and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_text(merge: *mut WtMerge, text: *const c_char, line_breaks: i32) {
    if let Some(WtMerge(merge, _, wanted)) = unsafe { merge.as_mut() } {
        merge.provide(wanted, unsafe { text_document(text, line_breaks) });
    }
}

/// What was typed for a step of the kind "ask".
///
/// # Safety
/// `merge` must be a live merge and `answer` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_answer(merge: *mut WtMerge, answer: *const c_char) {
    if let Some(WtMerge(merge, _, _)) = unsafe { merge.as_mut() } {
        merge.answer(unsafe { text(answer) }.unwrap_or_default());
    }
}

/// The merged letters as a new document, all of them after the step "done" and else the ones made
/// so far; frees the merge. It counts as changed: nobody has saved it.
///
/// # Safety
/// `merge` must come from wt_merge_new and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_finish(merge: *mut WtMerge) -> *mut WtSession {
    if merge.is_null() {
        return std::ptr::null_mut();
    }
    let WtMerge(merge, metrics, _) = *unsafe { Box::from_raw(merge) };
    let session = start(Session::open(merge.finish(), metrics.metrics));
    unsafe { (*session).2 = Document::default() };
    session
}

/// Ends a merge without its letters.
///
/// # Safety
/// `merge` must come from wt_merge_new and not be used afterwards.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_merge_free(merge: *mut WtMerge) {
    if !merge.is_null() {
        drop(unsafe { Box::from_raw(merge) });
    }
}

/// The Merge Helper's other commands and the field names: puts a text in the place of the
/// selection.
///
/// # Safety
/// `session` must be a live session and `text` a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_merge_text(session: *mut WtSession, text: *const c_char) {
    if let (Some(s), Some(text)) = unsafe { (crate::session(session), self::text(text)) } {
        s.insert_merge_text(text);
    }
}

/// The Merge Helper's DATA… and the data document it asks for when it opens: puts the command that
/// names the document in the place of the one the text has, or at its start; with null, for Cancel, only the insertion point goes there.
///
/// # Safety
/// `session` must be a live session and `name` null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_insert_data_command(session: *mut WtSession, name: *const c_char) {
    if let Some(s) = unsafe { crate::session(session) } {
        s.insert_data_command(unsafe { text(name) });
    }
}

/// The name in the text's DATA command, or null: with one the Merge Helper asks for no document.
///
/// # Safety
/// `session` must be a live session.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_data_command(session: *mut WtSession) -> *mut c_char {
    unsafe { crate::session(session) }.and_then(|s| s.data_command()).map_or(std::ptr::null_mut(), into_c)
}

/// The field names a data document gives, for the Merge Helper's Insert Fieldname menu, as a JSON
/// list; null if the bytes are no document of WriteNow, MacWrite or Word and no RTF.
///
/// # Safety
/// `data` must be null or point at `len` readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_field_names(data: *const u8, len: usize) -> *mut c_char {
    unsafe { read(data, len, &Even) }.map_or(std::ptr::null_mut(), |document| into_c(names(&document)))
}

/// The same with a text file, as wt_session_open_text takes it.
///
/// # Safety
/// `text` must be a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wt_field_names_text(text: *const c_char, line_breaks: i32) -> *mut c_char {
    let document = unsafe { text_document(text, line_breaks) };
    document.map_or(std::ptr::null_mut(), |document| into_c(names(&document)))
}

fn names(document: &Document) -> String {
    let data = Data::read(document).unwrap_or_default();
    let names: Vec<_> = data.names().map(json_string).collect();
    format!("[{}]", names.join(","))
}

unsafe fn read(data: *const u8, len: usize, metrics: &dyn Metrics) -> Option<Document> {
    if data.is_null() {
        return None;
    }
    let data = unsafe { std::slice::from_raw_parts(data, len) };
    crate::read_rich_text(data, metrics)
        .or_else(|| macwrite::read_to_insert(data, metrics))
        .or_else(|| writethen_core::wn2::read_any(data).ok())
}

/// Letters of one width: enough to find the names in a text, whose tables may take any width.
struct Even;

impl Metrics for Even {
    fn advance(&self, format: &CharFormat, _: char) -> f64 {
        f64::from(format.size / 2)
    }

    fn vertical(&self, format: &CharFormat) -> (f64, f64) {
        (f64::from(format.size), f64::from(format.size / 4))
    }
}
