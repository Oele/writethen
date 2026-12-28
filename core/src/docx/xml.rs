//! The XML in the parts of a .docx: read one tag at a time, or a small piece as a whole.
//!
//! As much of XML as such files may use (ECMA-376 part 2, 8.1.1: UTF-8 or UTF-16, and no definitions of their
//! own). A file that breaks its rules is read as far as it makes sense, and [`Xml::broken`] says so.

use std::borrow::Cow;

/// Elements within elements beyond this many are left out.
const DEEPEST: usize = 512;
/// The same in a [`Node`], and how many elements one may have.
const DEEPEST_NODE: usize = 40;
const MOST_NODES: usize = 20_000;

/// The vocabularies that WriteThen knows, each with the name it has in ECMA-376 part 1, in the Transitional
/// form, which Word writes, and in the Strict one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Ns {
    /// None: the names in relationships and in the list of the parts' types too.
    None,
    /// WordprocessingML.
    W,
    /// Relationships, as an attribute names one.
    R,
    /// Drawings, and where one stands in the text, and the shapes and groups of shapes in it.
    A,
    Wp,
    Wps,
    Wpg,
    /// A picture in one.
    Pic,
    /// Charts, and what Word makes of a list with SmartArt.
    Chart,
    Diagram,
    /// The drawings of older files.
    V,
    O,
    /// Formulas.
    M,
    /// The picture that WriteThen has beside the one that Word shows.
    Own,
    /// What an older program is to read instead.
    Mc,
    /// Word 2010's additions.
    W14,
    /// `xml:` itself.
    Xml,
    Other,
}

impl Ns {
    fn of(uri: &str) -> Ns {
        // Both forms end the same.
        let office = uri
            .strip_prefix("http://schemas.openxmlformats.org/")
            .or_else(|| uri.strip_prefix("http://purl.oclc.org/ooxml/"));
        let Some(rest) = office else {
            return match uri {
                "" => Ns::None,
                super::ORIGINAL => Ns::Own,
                "urn:schemas-microsoft-com:vml" => Ns::V,
                "urn:schemas-microsoft-com:office:office" => Ns::O,
                "http://schemas.microsoft.com/office/word/2010/wordml" => Ns::W14,
                "http://schemas.microsoft.com/office/word/2010/wordprocessingShape" => Ns::Wps,
                "http://schemas.microsoft.com/office/word/2010/wordprocessingGroup" => Ns::Wpg,
                _ => Ns::Other,
            };
        };
        match rest {
            "wordprocessingml/2006/main" | "wordprocessingml/main" => Ns::W,
            "officeDocument/2006/relationships" | "officeDocument/relationships" => Ns::R,
            "drawingml/2006/main" | "drawingml/main" => Ns::A,
            "drawingml/2006/wordprocessingDrawing" | "drawingml/wordprocessingDrawing" => Ns::Wp,
            "drawingml/2006/picture" | "drawingml/picture" => Ns::Pic,
            "drawingml/2006/chart" | "drawingml/chart" => Ns::Chart,
            "drawingml/2006/diagram" | "drawingml/diagram" => Ns::Diagram,
            "officeDocument/2006/math" | "officeDocument/math" => Ns::M,
            "markup-compatibility/2006" => Ns::Mc,
            "package/2006/relationships" | "package/2006/content-types" => Ns::None,
            _ => Ns::Other,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Attribute<'a> {
    pub(crate) ns: Ns,
    pub(crate) name: &'a str,
    pub(crate) value: Cow<'a, str>,
}

#[derive(Clone, Debug)]
pub(crate) struct Element<'a> {
    pub(crate) ns: Ns,
    pub(crate) name: &'a str,
    pub(crate) attributes: Vec<Attribute<'a>>,
}

impl Element<'_> {
    pub(crate) fn is(&self, ns: Ns, name: &str) -> bool {
        self.ns == ns && self.name == name
    }

    /// An attribute of the element's own vocabulary, with or without a prefix.
    pub(crate) fn get(&self, name: &str) -> Option<&str> {
        self.get_in(self.ns, name).or_else(|| self.get_in(Ns::None, name))
    }

    pub(crate) fn get_in(&self, ns: Ns, name: &str) -> Option<&str> {
        self.attributes.iter().find(|a| a.ns == ns && a.name == name).map(|a| &*a.value)
    }

    /// The attribute most of Word's elements have.
    pub(crate) fn val(&self) -> Option<&str> {
        self.get("val")
    }
}

/// An element with all that is in it, but for its text.
#[derive(Clone, Debug)]
pub(crate) struct Node<'a> {
    pub(crate) element: Element<'a>,
    pub(crate) children: Vec<Node<'a>>,
}

impl<'a> std::ops::Deref for Node<'a> {
    type Target = Element<'a>;

    fn deref(&self) -> &Element<'a> {
        &self.element
    }
}

impl<'a> Node<'a> {
    /// The first child of that name in the element's own vocabulary.
    pub(crate) fn child(&self, name: &str) -> Option<&Node<'a>> {
        self.child_in(self.ns, name)
    }

    pub(crate) fn child_in(&self, ns: Ns, name: &str) -> Option<&Node<'a>> {
        self.children.iter().find(|c| c.is(ns, name))
    }
}

#[derive(Debug)]
pub(crate) enum Event<'a> {
    Start(Element<'a>),
    End,
    Text(Cow<'a, str>),
}

#[derive(Clone)]
pub(crate) struct Xml<'a> {
    text: &'a str,
    at: usize,
    /// The names of the open elements, as they stand there, and how many prefixes were known before each.
    open: Vec<(&'a str, usize)>,
    prefixes: Vec<(&'a str, Ns)>,
    /// Elements that end before anything else is read.
    ending: usize,
    /// Open elements beyond the deepest.
    over: usize,
    /// Something was no XML, or was not all there.
    pub(crate) broken: bool,
}

/// The text of a part.
pub(crate) fn decode(bytes: &[u8]) -> Cow<'_, str> {
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units = rest.as_chunks::<2>().0.iter().map(|b| unit(*b));
        Cow::Owned(char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect())
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => wide(rest, u16::from_le_bytes),
        [0xfe, 0xff, rest @ ..] => wide(rest, u16::from_be_bytes),
        [b'<', 0, ..] => wide(bytes, u16::from_le_bytes),
        [0, b'<', ..] => wide(bytes, u16::from_be_bytes),
        _ => String::from_utf8_lossy(bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes)),
    }
}

impl<'a> Xml<'a> {
    pub(crate) fn new(text: &'a str) -> Xml<'a> {
        let prefixes = vec![("", Ns::None), ("xml", Ns::Xml)];
        Xml { text, at: 0, open: Vec::new(), prefixes, ending: 0, over: 0, broken: false }
    }

    /// How many elements are open.
    pub(crate) fn depth(&self) -> usize {
        self.open.len()
    }

    /// The next tag or stretch of text. An element that is empty ends right after it starts, and at the end of
    /// a part that was cut off all that is open does.
    pub(crate) fn next(&mut self) -> Option<Event<'a>> {
        loop {
            if self.ending > 0 {
                self.ending -= 1;
                let (_, prefixes) = self.open.pop()?;
                self.prefixes.truncate(prefixes);
                return Some(Event::End);
            }
            let rest = &self.text[self.at..];
            if rest.is_empty() {
                if self.open.is_empty() {
                    return None;
                }
                self.broken = true;
                self.ending = self.open.len();
                continue;
            }
            let Some(tag) = rest.strip_prefix('<') else {
                let end = rest.find('<').unwrap_or(rest.len());
                self.at += end;
                if self.over > 0 {
                    continue;
                }
                let text = &rest[..end];
                if text.contains('\r') {
                    // Windows ends a line with two signs, which are one in XML; one that is meant has a number.
                    let text = text.replace("\r\n", "\n").replace('\r', "\n");
                    return Some(Event::Text(Cow::Owned(self.unescape(&text).into_owned())));
                }
                return Some(Event::Text(self.unescape(text)));
            };
            if let Some(inside) = tag.strip_prefix("![CDATA[") {
                let end = self.past(inside, "]]>");
                if self.over == 0 {
                    return Some(Event::Text(Cow::Borrowed(end)));
                }
            } else if let Some(inside) = tag.strip_prefix("!--") {
                self.past(inside, "-->");
            } else if let Some(inside) = tag.strip_prefix('?') {
                self.past(inside, "?>");
            } else if let Some(inside) = tag.strip_prefix('!') {
                // A definition, of which such a file has none.
                self.broken = true;
                self.past(inside, ">");
            } else if let Some(inside) = tag.strip_prefix('/') {
                let name = self.past(inside, ">").trim_end();
                self.close(name);
            } else if let Some(element) = self.start(tag) {
                return Some(Event::Start(element));
            }
        }
    }

    /// Goes past `end` and gives what is before it.
    fn past(&mut self, inside: &'a str, end: &str) -> &'a str {
        let start = self.text.len() - inside.len();
        match inside.find(end) {
            Some(at) => {
                self.at = start + at + end.len();
                &inside[..at]
            }
            None => {
                self.broken = true;
                self.at = self.text.len();
                inside
            }
        }
    }

    fn close(&mut self, name: &str) {
        if self.over > 0 {
            self.over -= 1;
            return;
        }
        // Those that were not closed end with it; one that was never open does nothing.
        match self.open.iter().rev().position(|(open, _)| *open == name) {
            Some(at) => {
                self.broken |= at > 0;
                self.ending = at + 1;
            }
            None => self.broken = true,
        }
    }

    /// Reads the start of an element; None if there is none to be told of.
    fn start(&mut self, tag: &'a str) -> Option<Element<'a>> {
        let start = self.text.len() - tag.len();
        let stops = |c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>' | '<' | '=');
        let name = &tag[..tag.find(stops).unwrap_or(tag.len())];
        if name.is_empty() {
            // A sign that stands for itself.
            self.broken = true;
            self.at = start;
            return None;
        }
        let mut at = name.len();
        let mut raw: Vec<(&'a str, &'a str)> = Vec::new();
        let empty = loop {
            at += tag[at..].len() - tag[at..].trim_ascii_start().len();
            let rest = &tag[at..];
            if rest.starts_with('>') {
                at += 1;
                break false;
            }
            if rest.starts_with("/>") {
                at += 2;
                break true;
            }
            if rest.is_empty() || rest.starts_with('<') {
                self.broken = true;
                break false;
            }
            let word = &rest[..rest.find(stops).unwrap_or(rest.len())];
            let value = rest[word.len()..].trim_ascii_start().strip_prefix('=').map(str::trim_ascii_start);
            let quote = value.and_then(|v| v.chars().next()).filter(|c| matches!(c, '"' | '\''));
            let value = quote.and_then(|q| {
                let inside = &value?[1..];
                Some(&inside[..inside.find(q)?])
            });
            let Some(value) = value.filter(|_| !word.is_empty()) else {
                self.broken = true;
                at += word.len().max(rest.chars().next().map_or(1, char::len_utf8));
                continue;
            };
            raw.push((word, value));
            // Both are pieces of the text: behind the value and its quotation mark.
            at = value.as_ptr() as usize - tag.as_ptr() as usize + value.len() + 1;
        };
        self.at = start + at;
        if self.over > 0 || self.open.len() >= DEEPEST {
            self.broken = true;
            self.over += usize::from(!empty);
            return None;
        }
        self.open.push((name, self.prefixes.len()));
        self.ending = usize::from(empty);
        for (word, value) in &raw {
            let prefix = if *word == "xmlns" { Some("") } else { word.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                self.prefixes.push((prefix, Ns::of(value.trim())));
            }
        }
        let (ns, name) = self.resolve(name);
        let mut attributes = Vec::with_capacity(raw.len());
        for (word, value) in raw {
            if word == "xmlns" || word.starts_with("xmlns:") {
                continue;
            }
            let (ns, name) = if word.contains(':') { self.resolve(word) } else { (Ns::None, word) };
            attributes.push(Attribute { ns, name, value: self.unescape(value) });
        }
        Some(Element { ns, name, attributes })
    }

    fn resolve(&self, name: &'a str) -> (Ns, &'a str) {
        let (prefix, name) = name.split_once(':').unwrap_or(("", name));
        let known = self.prefixes.iter().rev().find(|(p, _)| *p == prefix);
        // Nobody uses these for anything else, should a file not say what they are.
        let usual = || match prefix {
            "w" => Ns::W,
            "r" => Ns::R,
            _ => Ns::Other,
        };
        (known.map_or_else(usual, |(_, ns)| *ns), name)
    }

    fn unescape<'t>(&mut self, text: &'t str) -> Cow<'t, str> {
        if !text.contains('&') {
            return Cow::Borrowed(text);
        }
        let mut out = String::with_capacity(text.len());
        let mut parts = text.split('&');
        out.push_str(parts.next().unwrap_or_default());
        for part in parts {
            let (name, rest) = part.split_once(';').unwrap_or((part, ""));
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => name.strip_prefix('#').and_then(|n| {
                    let hex = n.strip_prefix(['x', 'X']);
                    let n = hex.map_or_else(|| n.parse(), |hex| u32::from_str_radix(hex, 16));
                    char::from_u32(n.ok()?)
                }),
            };
            match c {
                Some(c) => {
                    out.push(c);
                    out.push_str(rest);
                }
                None => {
                    self.broken = true;
                    out.push('&');
                    out.push_str(part);
                }
            }
        }
        Cow::Owned(out)
    }

    /// Goes past the end of the element that has just started.
    pub(crate) fn skip(&mut self) {
        let depth = self.depth();
        while self.depth() >= depth && self.next().is_some() {}
    }

    /// The element that has just started as a whole; its end is read too.
    pub(crate) fn node(&mut self, element: Element<'a>) -> Node<'a> {
        let mut count = 0;
        self.child(element, 0, &mut count)
    }

    fn child(&mut self, element: Element<'a>, depth: usize, count: &mut usize) -> Node<'a> {
        let mut node = Node { element, children: Vec::new() };
        *count += 1;
        if depth == DEEPEST_NODE {
            self.skip();
            return node;
        }
        while let Some(event) = self.next() {
            match event {
                Event::End => break,
                Event::Start(_) if *count >= MOST_NODES => self.skip(),
                Event::Start(e) => {
                    let child = self.child(e, depth + 1, count);
                    node.children.push(child);
                }
                Event::Text(_) => {}
            }
        }
        node
    }
}

/// Text for XML: without the control characters it cannot have, and with the signs that mean something in it
/// as words.
pub(crate) fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            // As they are they would be read as spaces.
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            '\0'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {}
            c => out.push(c),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What is read, in a line.
    fn events(text: &str) -> (String, bool) {
        let mut xml = Xml::new(text);
        let mut out = String::new();
        while let Some(event) = xml.next() {
            match event {
                Event::Start(e) => {
                    out.push_str(&format!("<{:?}:{}", e.ns, e.name));
                    for a in &e.attributes {
                        out.push_str(&format!(" {:?}:{}={}", a.ns, a.name, a.value));
                    }
                    out.push('>');
                }
                Event::End => out.push_str("</>"),
                Event::Text(t) => out.push_str(&t),
            }
        }
        (out, xml.broken)
    }

    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

    #[test]
    fn tags_and_text() {
        let xml = format!(
            "<?xml version=\"1.0\"?><!-- a > b --><w:p xmlns:w=\"{W}\"><w:t w:val='a \"b\"' x=\"&lt;1\">\
             A &amp; B&#8364;&#x20AC;<![CDATA[<c>]]></w:t ><w:tab/></w:p>"
        );
        assert_eq!(
            events(&xml),
            (
                "<W:p><W:t W:val=a \"b\" None:x=<1>A & B€€<c></></><W:tab></></>"
                    .replace("</></><W:tab>", "</><W:tab>"),
                false
            )
        );
    }

    /// Prefixes are the file's own, and hold as far as the element that says them.
    #[test]
    fn vocabularies() {
        let strict = "http://purl.oclc.org/ooxml/wordprocessingml/main";
        let xml = format!("<ns0:p xmlns:ns0='{strict}'><t xmlns='{W}'><b/></t><t/><m:x/></ns0:p>");
        let read = events(&xml).0;
        assert_eq!(read, "<W:p><W:t><W:b></></><None:t></><Other:x></></>");
    }

    #[test]
    fn broken_files() {
        let read = |s: &str| events(s);
        assert_eq!(read("<a><b>text"), ("<None:a><None:b>text</></>".into(), true));
        assert_eq!(read("<a><b>t</a>u"), ("<None:a><None:b>t</></>u".into(), true));
        assert_eq!(read("<a></b>t</a>"), ("<None:a>t</>".into(), true));
        assert_eq!(read("<a b c='1' d=2 e='3>"), ("<None:a None:c=1></>".into(), true));
        assert_eq!(read("a < b &foo; &#xffffffff; &"), ("a  b &foo; &#xffffffff; &".into(), true));
        assert_eq!(read("<!DOCTYPE a [<!ENTITY b 'c'>]><a/>").0, "]><None:a></>".to_owned());
        for s in ["<", "</", "<a", "<a ", "<a b", "<a b=", "<a b='", "<!", "<!--", "<![CDATA[", "<?", "&#;"] {
            events(s);
        }
        // More than anybody nests.
        let deep = "<a>".repeat(100_000) + "x" + &"</a>".repeat(100_000);
        let (read, broken) = events(&deep);
        assert!(broken && read.matches("</>").count() == DEEPEST);
    }

    #[test]
    fn nodes() {
        let text = "<a><b c='1'><d/></b>text<e/></a><f/>";
        let mut xml = Xml::new(text);
        let Some(Event::Start(a)) = xml.next() else { panic!() };
        let node = xml.node(a);
        assert_eq!(node.children.len(), 2);
        assert_eq!(node.child("b").unwrap().get("c"), Some("1"));
        assert!(matches!(xml.next(), Some(Event::Start(f)) if f.name == "f"));
        assert!(matches!(xml.next(), Some(Event::End)) && xml.next().is_none());
        let deep = "<a>".repeat(400);
        let mut xml = Xml::new(&deep);
        let Some(Event::Start(a)) = xml.next() else { panic!() };
        xml.node(a);
        assert!(xml.next().is_none());
    }

    #[test]
    fn texts() {
        assert_eq!(decode(b"\xef\xbb\xbf<a>"), "<a>");
        assert_eq!(decode(b"\xff\xfe<\0a\0"), "<a");
        assert_eq!(decode(b"\0<\0a"), "<a");
        let mut out = String::new();
        escape("a<b> & \"c\"\u{1}\t", &mut out);
        assert_eq!(out, "a&lt;b&gt; &amp; &quot;c&quot;&#9;");
    }
}
