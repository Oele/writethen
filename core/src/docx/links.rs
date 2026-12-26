//! The links and fields of a document that came from Word (`of_word.rs`), where their text is still there.

use std::fmt::Write;

use super::{Relations, escape};
use crate::document::Paragraph;
use crate::of_word::{Field, Link, OfWord};

/// What a run is in.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct Within<'a> {
    pub(super) link: Option<&'a Link>,
    pub(super) field: Option<&'a Field>,
}

/// The link and the field that each run of a paragraph goes out in. A link whose text was its address and is another
/// one now goes nowhere, and neither does one without text; a field only goes with the text that it had.
pub(super) fn within(p: &Paragraph) -> Vec<Within<'_>> {
    let of = |i: usize| p.runs()[i].of_word.as_deref();
    let mut out = vec![Within::default(); p.runs().len()];
    for (runs, text) in stretches(p, |i| of(i).and_then(|of: &OfWord| of.link.as_ref())) {
        let link = of(runs.start).and_then(|of| of.link.as_ref());
        let is_whole = |link: &&Link| !link.shows_address || Link::is_shown_in(&link.to, text);
        let link = link.filter(is_whole).filter(|_| !text.trim().is_empty());
        out[runs].iter_mut().for_each(|within| within.link = link);
    }
    let number = |i: usize| of(i).and_then(|of| of.field.as_ref()).map(|field| field.number);
    for (runs, text) in stretches(p, number) {
        let field = of(runs.start).and_then(|of| of.field.as_ref()).filter(|field| field.shown == text);
        let link = out[runs.start].link;
        if out[runs.clone()].iter().all(|within| within.link == link) {
            out[runs].iter_mut().for_each(|within| within.field = field);
        }
    }
    out
}

/// The runs beside each other that have the same, each with their text.
fn stretches<T: PartialEq>(
    p: &Paragraph,
    of: impl Fn(usize) -> Option<T>,
) -> Vec<(std::ops::Range<usize>, &str)> {
    let mut out: Vec<(std::ops::Range<usize>, &str)> = Vec::new();
    let (mut from, mut offset) = (0, 0);
    let mut last = None;
    for (i, run) in p.runs().iter().enumerate() {
        let now = of(i);
        if now.is_none() || now != last {
            from = offset;
        }
        offset += run.len;
        match out.last_mut().filter(|_| now == last) {
            Some((runs, text)) if now.is_some() => {
                runs.end = i + 1;
                *text = &p.text()[from..offset];
            }
            _ if now.is_some() => out.push((i..i + 1, &p.text()[from..offset])),
            _ => {}
        }
        last = now;
    }
    out
}

impl Within<'_> {
    /// Ends what the run before was in and this one is not, and begins what is new.
    pub(super) fn go_on(self, before: Within, relations: &mut Relations, out: &mut String) {
        if self == before {
            return;
        }
        if before.field.is_some() {
            out.push_str("</w:fldSimple>");
        }
        if self.link != before.link {
            if let Some(link) = before.link {
                out.push_str(if link.instruction.is_some() { "</w:fldSimple>" } else { "</w:hyperlink>" });
            }
            match self.link {
                Some(Link { instruction: Some(instruction), .. }) => field(instruction, out),
                Some(link) => {
                    let id = relations.outside("hyperlink", &link.to);
                    write!(out, "<w:hyperlink r:id=\"{id}\"").unwrap();
                    for (name, says) in [("anchor", &link.place), ("tooltip", &link.tip)] {
                        if let Some(says) = says {
                            write!(out, " w:{name}=\"").unwrap();
                            escape(says, out);
                            out.push('"');
                        }
                    }
                    out.push_str(" w:history=\"1\">");
                }
                None => {}
            }
        }
        if let Some(of) = self.field {
            field(&of.instruction, out);
        }
    }
}

/// Begins a field.
pub(super) fn field(instruction: &str, out: &mut String) {
    out.push_str("<w:fldSimple w:instr=\" ");
    escape(instruction, out);
    out.push_str(" \">");
}
