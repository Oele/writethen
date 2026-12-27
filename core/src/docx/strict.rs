//! Whether a part of a file is XML to a reader that is strict about it, as Word is. The core's own reader takes what it
//! can get and knows namespaces by their prefixes, so it cannot tell.

use std::collections::HashSet;

/// The namespace whose attributes name other prefixes.
const COMPATIBILITY: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

/// What is wrong with it first, by XML 1.0 and Namespaces in XML 1.0. One with a DOCTYPE is refused, as Word does.
pub fn fault(xml: &str) -> Option<String> {
    let reader = Reader { xml, at: 0, open: Vec::new(), spaces: Vec::new() };
    let at = |(at, what): (usize, String)| {
        let from = (0..=at.saturating_sub(60)).rev().find(|&i| xml.is_char_boundary(i)).unwrap_or(0);
        format!("{what} behind {:?}", &xml[from..at])
    };
    reader.read().err().map(at)
}

/// The first of the parts of a file, by their names, that is no XML and should be.
pub fn fault_in_parts(parts: impl IntoIterator<Item = (String, Vec<u8>)>) -> Option<String> {
    let of_xml = |name: &str| [".xml", ".rels"].iter().any(|kind| name.ends_with(kind));
    parts.into_iter().filter(|(name, _)| of_xml(name)).find_map(|(name, bytes)| {
        match str::from_utf8(&bytes) {
            Ok(text) => fault(text).map(|what| format!("{name}: {what}")),
            Err(error) => Some(format!("{name}: {error}")),
        }
    })
}

type Found<T> = Result<T, (usize, String)>;

struct Reader<'a> {
    xml: &'a str,
    at: usize,
    /// The elements that are open: their names, and how many namespaces were bound before them.
    open: Vec<(&'a str, usize)>,
    /// Prefixes, "" for the elements without one, and their namespaces.
    spaces: Vec<(&'a str, String)>,
}

impl<'a> Reader<'a> {
    fn read(mut self) -> Found<()> {
        let mut has_root = false;
        self.take("\u{feff}");
        if self.rest().starts_with("<?xml ") {
            self.until("?>")?;
        }
        while !self.rest().is_empty() {
            let text = self.rest().find('<').unwrap_or(self.rest().len());
            let text = &self.rest()[..text];
            if self.open.is_empty() && !text.trim_matches([' ', '\t', '\r', '\n']).is_empty() {
                return self.wrong("text outside the root");
            }
            if text.contains("]]>") {
                return self.wrong("]]> in a text");
            }
            self.value(text)?;
            self.at += text.len();
            if self.rest().is_empty() {
                break;
            }
            if self.take("<!--") {
                let comment = self.until("-->")?;
                if comment.contains("--") || comment.ends_with('-') {
                    return self.wrong("-- in a comment");
                }
            } else if self.take("<![CDATA[") {
                if self.open.is_empty() {
                    return self.wrong("text outside the root");
                }
                self.until("]]>")?;
            } else if self.take("<?") {
                let name = self.name()?;
                if name.eq_ignore_ascii_case("xml") || name.contains(':') {
                    return self.wrong("a declaration that is not at the start");
                }
                self.until("?>")?;
            } else if self.take("</") {
                let name = self.name()?;
                self.space();
                let Some((open, bound)) = self.open.pop().filter(|(open, _)| *open == name) else {
                    return self.wrong("the end of another element");
                };
                debug_assert_eq!(open, name);
                self.spaces.truncate(bound);
                self.need(">")?;
            } else if self.take("<!") {
                return self.wrong("a DOCTYPE");
            } else {
                self.need("<")?;
                if self.open.is_empty() && std::mem::replace(&mut has_root, true) {
                    return self.wrong("a second root");
                }
                self.element()?;
            }
        }
        match self.open.last() {
            Some((name, _)) => self.wrong(&format!("no end of {name}")),
            None if !has_root => self.wrong("no root"),
            None => Ok(()),
        }
    }

    /// The start of an element, behind its `<`.
    fn element(&mut self) -> Found<()> {
        let bound = self.spaces.len();
        let name = self.name()?;
        let mut attributes: Vec<(&str, String)> = Vec::new();
        let is_empty = loop {
            let has_space = self.space();
            if self.take("/>") {
                break true;
            }
            if self.take(">") {
                break false;
            }
            if !has_space {
                return self.wrong("no space before an attribute");
            }
            let name = self.name()?;
            self.space();
            self.need("=")?;
            self.space();
            let quote = if self.take("\"") {
                "\""
            } else {
                self.need("'")?;
                "'"
            };
            let from = self.at;
            let raw = self.until(quote)?;
            if raw.contains('<') {
                return self.wrong("< in an attribute");
            }
            let end = std::mem::replace(&mut self.at, from);
            let value = self.value(raw)?;
            self.at = end;
            if attributes.iter().any(|(other, _)| *other == name) {
                return self.wrong(&format!("{name} twice"));
            }
            attributes.push((name, value));
        };
        for (name, value) in &attributes {
            let prefix = match name.split_once(':') {
                Some(("xmlns", prefix)) => prefix,
                None if *name == "xmlns" => "",
                _ => continue,
            };
            if !prefix.is_empty() && value.is_empty() || matches!(prefix, "xmlns" | "xml") {
                return self.wrong(&format!("no such namespace as that of {prefix}"));
            }
            self.spaces.push((prefix, value.clone()));
        }
        self.space_of(name)?;
        let mut seen = HashSet::new();
        for (name, value) in
            attributes.iter().filter(|(name, _)| *name != "xmlns" && !name.starts_with("xmlns:"))
        {
            let Some((_, own)) = name.split_once(':') else { continue };
            let space = self.space_of(name)?;
            if !seen.insert((space.clone(), own)) {
                return self.wrong(&format!("{name} twice, by another prefix"));
            }
            // They name prefixes that a reader has to know.
            if space == COMPATIBILITY && matches!(own, "Ignorable" | "MustUnderstand") {
                self.all_bound(value)?;
            }
        }
        let is_choice = name.ends_with(":Choice") && self.space_of(name)? == COMPATIBILITY;
        if let Some((_, value)) = attributes.iter().find(|(name, _)| is_choice && *name == "Requires") {
            self.all_bound(value)?;
        }
        if is_empty {
            self.spaces.truncate(bound);
        } else {
            self.open.push((name, bound));
        }
        Ok(())
    }

    fn all_bound(&self, prefixes: &str) -> Found<()> {
        prefixes.split_whitespace().try_for_each(|prefix| self.space_of(&format!("{prefix}:")).map(|_| ()))
    }

    /// The namespace of a name.
    fn space_of(&self, name: &str) -> Found<String> {
        let prefix = name.split_once(':').map_or("", |(prefix, _)| prefix);
        match self.spaces.iter().rev().find(|(bound, _)| *bound == prefix) {
            Some((_, space)) => Ok(space.clone()),
            None if prefix.is_empty() => Ok(String::new()),
            None if prefix == "xml" => Ok("http://www.w3.org/XML/1998/namespace".to_owned()),
            None => self.wrong(&format!("the prefix {prefix} is not bound")),
        }
    }

    /// What a text or an attribute says, with its characters and references checked.
    fn value(&self, raw: &str) -> Found<String> {
        let is_one = |c: char| match c {
            '\t' | '\n' | '\r' => true,
            '\u{fffe}' | '\u{ffff}' => false,
            c => c >= ' ',
        };
        if let Some(c) = raw.chars().find(|c| !is_one(*c)) {
            return self.wrong(&format!("the character {:04X}", u32::from(c)));
        }
        let mut parts = raw.split('&');
        let mut value = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            let Some((name, rest)) = part.split_once(';') else { return self.wrong("& by itself") };
            let number = match name.strip_prefix('#').map(|n| (n, n.strip_prefix('x'))) {
                Some((_, Some(hex))) => u32::from_str_radix(hex, 16).ok(),
                Some((decimal, _)) => decimal.parse().ok(),
                None => None,
            };
            let c = match name {
                "amp" => Some('&'),
                "lt" => Some('<'),
                "gt" => Some('>'),
                "quot" => Some('"'),
                "apos" => Some('\''),
                _ => number.and_then(char::from_u32).filter(|&c| is_one(c)),
            };
            let Some(c) = c else { return self.wrong(&format!("&{name};")) };
            value.push(c);
            value.push_str(rest);
        }
        Ok(value)
    }

    /// A name, with at most one prefix.
    fn name(&mut self) -> Found<&'a str> {
        let rest = self.rest();
        let end = rest.find(|c: char| !(c.is_alphanumeric() || matches!(c, ':' | '_' | '-' | '.' | '·')));
        let name = &rest[..end.unwrap_or(rest.len())];
        let begins = |part: &str| part.starts_with(|c: char| c.is_alphabetic() || c == '_');
        if name.split(':').count() > 2 || !name.split(':').all(begins) {
            return self.wrong("no name");
        }
        self.at += name.len();
        Ok(name)
    }

    fn rest(&self) -> &'a str {
        &self.xml[self.at..]
    }

    fn take(&mut self, sign: &str) -> bool {
        let is_here = self.rest().starts_with(sign);
        self.at += if is_here { sign.len() } else { 0 };
        is_here
    }

    fn need(&mut self, sign: &str) -> Found<()> {
        if self.take(sign) { Ok(()) } else { self.wrong(&format!("no {sign}")) }
    }

    /// What stands before a sign, which is passed over too.
    fn until(&mut self, sign: &str) -> Found<&'a str> {
        let Some(end) = self.rest().find(sign) else { return self.wrong(&format!("no {sign}")) };
        let before = &self.rest()[..end];
        self.at += end + sign.len();
        Ok(before)
    }

    fn space(&mut self) -> bool {
        let rest = self.rest().trim_start_matches([' ', '\t', '\r', '\n']);
        let length = self.rest().len() - rest.len();
        self.at += length;
        length > 0
    }

    fn wrong<T>(&self, what: &str) -> Found<T> {
        Err((self.at, what.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::fault;

    #[test]
    fn a_strict_reader() {
        let good = [
            "<a/>",
            "<?xml version=\"1.0\"?>\n<!-- one --><a b='1' c = \"&#9;&amp;>\" >x&#x41;<![CDATA[<]]></a >\n<?end?>",
            "<p:a xmlns:p=\"one\" p:b=\"1\" b=\"2\" xml:space=\"preserve\"><p:c/></p:a>",
            "<a><b xmlns:p=\"one\"><p:c/></b><b xmlns:p=\"two\"><p:c/></b></a>",
        ];
        good.iter().for_each(|xml| assert_eq!(fault(xml), None, "{xml}"));
        let mc = "xmlns:mc=\"http://schemas.openxmlformats.org/markup-compatibility/2006\"";
        let bad = [
            "",
            "text",
            "<a>",
            "<a></b>",
            "<a/><b/>",
            "<a/>text",
            "</a>",
            "<a b=\"1\" b=\"2\"/>",
            "<a b=\"1\"c=\"2\"/>",
            "<a b=1/>",
            "<a b=\"<\"/>",
            "<a>&</a>",
            "<a>&nbsp;</a>",
            "<a>&#1;</a>",
            "<a>\u{1}</a>",
            "<a>]]></a>",
            "<a><!-- a -- b --></a>",
            "<1/>",
            "<a:b:c xmlns:a=\"one\"/>",
            "<!DOCTYPE a><a/>",
            "<a> <?xml version=\"1.0\"?></a>",
            // Namespaces.
            "<p:a/>",
            "<a p:b=\"1\"/>",
            "<a><b xmlns:p=\"one\"/><p:c/></a>",
            "<a xmlns:p=\"one\" xmlns:q=\"one\" p:b=\"1\" q:b=\"2\"/>",
            "<a xmlns:p=\"\"/>",
            &format!("<a {mc} mc:Ignorable=\"p\"/>"),
            &format!("<mc:Choice {mc} Requires=\"p\"/>"),
        ];
        bad.iter().for_each(|xml| assert!(fault(xml).is_some(), "{xml}"));
    }
}
