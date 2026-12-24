//! The web page, which is part of the program: build.rs puts it in.

use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/page.rs"));

/// The page's address. Nothing outside the program answers to it.
pub const SCHEME: &str = "writethen";
pub const HOME: &str = "writethen://page/";
/// Where the guide is.
pub const GUIDE: &str = "writethen://page/guide/";

/// Nothing but what the program itself has: the page can reach neither the network nor other files.
pub const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
     img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'";

/// The guide's first page in a language, by its code: the other languages than English have a folder there.
pub fn first(language: &str) -> String {
    let folder = if language == "en" { String::new() } else { format!("{language}/") };
    format!("{GUIDE}{folder}index.html")
}

/// What the page gets when it asks for something.
pub struct Response {
    pub status: u32,
    pub kind: &'static str,
    pub bytes: Cow<'static, [u8]>,
}

impl Response {
    pub fn told(status: u32, text: impl Into<String>) -> Self {
        Self { status, kind: "text/plain; charset=utf-8", bytes: text.into().into_bytes().into() }
    }

    /// One of the page's own files, by the path in its address.
    pub fn file(path: &str) -> Self {
        match file(path) {
            Some((bytes, kind)) => Self { status: 200, kind, bytes: bytes.into() },
            None => Self::told(404, "There is no such file."),
        }
    }

    pub fn headers(&self) -> [(&'static str, &'static str); 3] {
        [("Content-Type", self.kind), ("Content-Security-Policy", POLICY), ("Cache-Control", "no-store")]
    }
}

/// A file of the page and its type; its first page for an empty name.
pub fn file(name: &str) -> Option<(&'static [u8], &'static str)> {
    let name = if name.is_empty() { "index.html" } else { name };
    let (_, bytes) = FILES.iter().find(|(known, _)| *known == name)?;
    let kind = match name.rsplit('.').next()? {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript",
        "css" => "text/css",
        "wasm" => "application/wasm",
        "svg" => "image/svg+xml",
        "ttf" => "font/ttf",
        "png" => "image/png",
        _ => "text/plain; charset=utf-8",
    };
    Some((bytes, kind))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_page_is_in_the_program() {
        assert_eq!(file("").unwrap().1, "text/html; charset=utf-8");
        assert!(file("writethen_web.wasm").unwrap().0.starts_with(b"\0asm"));
        assert!(file("words/english.txt").is_some() && file("words/dutch.txt").is_some());
        assert_eq!(file("guide/pictures/window.png").unwrap().1, "image/png");
        let languages = writethen_core::words::Language::all();
        for code in languages.iter().map(|(code, _)| *code).chain(["en"]) {
            assert!(file(first(code).strip_prefix(HOME).unwrap()).is_some(), "the guide in {code}");
        }
        assert!(file("../Cargo.toml").is_none());
    }
}
