//! WriteThen in another language, through the C interface. One test, in a program of its own: the language is the
//! same for every session.

use std::ffi::{CStr, CString, c_char, c_void};
use writethen_ffi::*;

extern "C" fn advance(_: *mut c_void, _: *const c_char, size: u16, _: u8, _: u32) -> f64 {
    f64::from(size / 2)
}

extern "C" fn vertical(
    _: *mut c_void,
    _: *const c_char,
    size: u16,
    _: u8,
    ascent: *mut f64,
    descent: *mut f64,
) {
    unsafe { (*ascent, *descent) = (f64::from(size), 3.0) };
}

fn metrics() -> WtMetrics {
    WtMetrics { context: std::ptr::null_mut(), advance, vertical, cluster_advance: None }
}

fn take(s: *mut c_char) -> String {
    let out = unsafe { CStr::from_ptr(s) }.to_str().unwrap().to_owned();
    unsafe { wt_string_free(s) };
    out
}

fn saved(s: *mut WtSession) -> Vec<u8> {
    let mut len = 0;
    let bytes = unsafe { wt_save(s, &mut len) };
    let out = unsafe { std::slice::from_raw_parts(bytes, len) }.to_vec();
    unsafe { wt_bytes_free(bytes, len) };
    out
}

#[test]
fn a_document_is_the_same_in_every_language() {
    let c = |s: &str| CString::new(s).unwrap();
    let speak = |code: &str| unsafe { wt_set_language(c(code).as_ptr(), true) };
    let say = |text: &str| {
        let said = unsafe { wt_say(c(text).as_ptr(), c("").as_ptr()) };
        (!said.is_null()).then(|| take(said))
    };
    assert_eq!(
        take(wt_languages_json()),
        r#"[{"code":"en","name":"English"},{"code":"nl","name":"Nederlands"}]"#
    );
    assert_eq!(say("Cut"), None);

    // A date that stays up to date, a style of the document's own, and a line that breaks after the date in one
    // language and before it in the other.
    let s = wt_session_new(metrics());
    unsafe {
        wt_set_clock(s, 2026, 12, 24, 19, 5);
        wt_type(s, c("On this day, which is a day like every other day in December: ").as_ptr());
        wt_insert(s, 4);
        for action in [1, 4, 5] {
            wt_date_time(s, action);
        }
        wt_type(s, c(" and more").as_ptr());
        wt_key(s, c("alt+shift+y").as_ptr());
        let styles = take(wt_styles_json(s));
        assert!(styles.contains(r#""name":"Paragraph Style-1""#), "{styles}");
        wt_key(s, c("Return").as_ptr());
        assert!(take(wt_view_json(s)).contains("Thu, Dec 24, 2026"));
        let english = saved(s);

        speak("nl-BE");
        assert_eq!(say("Cut").as_deref(), Some("Knip"));
        assert_eq!(say("no text of the program's"), None);
        let view = take(wt_view_json(s));
        assert!(view.contains("do 24 dec 2026") && !view.contains("Thu"), "{view}");
        assert!(saved(s) == english, "a language changed what is saved");
        let other = wt_session_open(english.as_ptr(), english.len(), metrics());
        wt_set_clock(other, 2026, 12, 24, 19, 5);
        assert!(take(wt_view_json(other)).contains("do 24 dec 2026"));
        assert!(take(wt_print_json(other)).contains("do 24 dec 2026"));
        assert!(saved(other) == english, "opened and saved unchanged in another language");

        // WriteNow's styles, and those WriteThen gave a name, are called something else on the screen only.
        let styles = take(wt_styles_json(other));
        for name in ["Hoofdtekst", "Koptekst", "Alineastijl-1", "Geen tekenstijl"] {
            assert!(styles.contains(&format!(r#""name":"{name}""#)), "{name}: {styles}");
        }
        assert!(!styles.contains("Style"), "{styles}");
        wt_style_list(other, 4, 8);
        let dialog = take(wt_styles_json(other));
        assert!(dialog.contains(r#""kind":"paragraph","name":"Alineastijl-1""#), "{dialog}");
        assert!(dialog.contains("Lettertype = "), "{dialog}");
        wt_style_dialog_name(other, c("Alineastijl-1").as_ptr());
        wt_key(other, c("Return").as_ptr());
        let bytes = saved(other);
        let has = |name: &str| bytes.windows(name.len()).any(|part| part == name.as_bytes());
        assert!(has("Paragraph Style-1") && !has("Alineastijl"));
        // What the menus go by is English.
        wt_type(other, c("x").as_ptr());
        assert_eq!(take(wt_undo_item(other)), "Undo Typing");
        wt_key(other, c("alt+z").as_ptr());
        assert!(take(wt_palette_json(other, false)).contains(r#""name":"Donkerste rood""#));
        assert!(take(wt_reading_json(other)).contains(r#""place":"Pagina 1""#));

        speak("en");
        assert!(take(wt_view_json(other)).contains("Thu, Dec 24, 2026"));
        assert!(take(wt_styles_json(other)).contains("Body Style"));
        for session in [s, other] {
            wt_session_free(session);
        }
    }
}
