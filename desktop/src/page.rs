//! The web page, which is part of the program: build.rs puts it in.

include!(concat!(env!("OUT_DIR"), "/page.rs"));

/// The page's address. Nothing outside the program answers to it.
pub const SCHEME: &str = "writethen";
pub const HOME: &str = "writethen://page/";

/// Nothing but what the program itself has: the page can reach neither the network nor other files.
pub const POLICY: &str = "default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; \
     img-src 'self' blob: data:; font-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'";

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
        assert!(file("words/english.txt").is_some());
        assert!(file("../Cargo.toml").is_none());
    }
}
