//! The characters that Mac OS Roman has no byte for (spec/file-format.md, "The characters Mac OS Roman
//! lacks").
//!
//! WriteNow's documents hold Mac OS Roman. For a character that has no byte there the text gets a
//! question mark, and the file has beside it, in a block that WriteNow leaves alone, a record of what each
//! of them is. A block of text or names is described by its place and its checksum, so that the characters
//! come back only where the text is still what was written.

use std::cell::OnceCell;
use std::collections::HashMap;

use crate::document::special;
use crate::mac_roman;
use crate::wn::{kind, record};

/// What a record starts with, and its version.
const MARK: &[u8; 16] = b"WriteThenUnicode";
const VERSION: u32 = 1;
/// The mark, the version and the checksum of what follows them.
const HEAD: usize = 24;
/// Before a block's characters: where the block is, its length, its checksum, how many runs follow.
const BLOCK_HEAD: usize = 16;
/// Before a run's characters: where they are in the block, and how many bytes they take here.
const RUN_HEAD: usize = 6;
/// A run has no more characters than this, so that a record can be cut to a length.
const RUN: usize = 1000;

/// Characters with the places of their bytes in a block's content, in order.
pub(crate) type Chars = Vec<(usize, char)>;

/// Bytes of a file, and which characters some of them stand for that the bytes do not tell.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Coded {
    pub bytes: Vec<u8>,
    pub chars: Chars,
}

impl Coded {
    /// A name, of at most 255 characters, after its length.
    pub fn name(name: &str) -> Coded {
        let mut out = Coded::default();
        out.bytes.push(name.chars().count().min(255) as u8);
        name.chars().take(255).for_each(|c| {
            let byte = out.code("", c);
            out.bytes.push(byte);
        });
        out
    }

    /// The byte for a character of text in `font`, which is about to be added.
    pub fn code(&mut self, font: &str, c: char) -> u8 {
        let byte = mac_roman::code_in(font, c).unwrap_or(b'?');
        if mac_roman::decode_byte(byte) != c {
            self.chars.push((self.bytes.len(), c));
        }
        byte
    }

    pub fn append(&mut self, other: Coded) {
        let at = self.bytes.len();
        self.bytes.extend(other.bytes);
        self.chars.extend(other.chars.into_iter().map(|(i, c)| (at + i, c)));
    }
}

impl From<Vec<u8>> for Coded {
    fn from(bytes: Vec<u8>) -> Coded {
        Coded { bytes, chars: Vec::new() }
    }
}

/// CRC-32, as in ZIP and PNG files.
pub(crate) fn checksum(bytes: &[u8]) -> u32 {
    const TABLE: [u32; 256] = {
        let mut table = [0; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut bit = 0;
            while bit < 8 {
                c = if c & 1 == 0 { c >> 1 } else { 0xedb8_8320 ^ c >> 1 };
                bit += 1;
            }
            table[i] = c;
            i += 1;
        }
        table
    };
    !bytes.iter().fold(!0, |crc, &b| TABLE[usize::from(crc as u8 ^ b)] ^ crc >> 8)
}

/// The blocks written so far that have characters to be recorded.
#[derive(Default)]
pub(crate) struct Written(Vec<(u32, u32, u32, Chars)>);

impl Written {
    /// Notes the content of the block at `at`.
    pub fn note(&mut self, at: u32, content: &[u8], chars: &[(usize, char)]) {
        if !chars.is_empty() {
            self.0.push((at, content.len() as u32, checksum(content), chars.to_vec()));
        }
    }

    /// The records, none longer than `most`; none at all if Mac OS Roman has every character.
    pub fn records(&self, most: usize) -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for (at, len, crc, chars) in &self.0 {
            // Where this block's number of runs is in the last record, once it has any there.
            let mut count: Option<usize> = None;
            // A run's characters have one byte each in the text, one after another.
            let runs = chars.chunk_by(|a, b| a.0 + 1 == b.0).flat_map(|run| run.chunks(RUN));
            for run in runs {
                let text: String = run.iter().map(|(_, c)| c).collect();
                let size = RUN_HEAD + text.len();
                if out.last().is_none_or(|r| r.len() + BLOCK_HEAD + size > most) {
                    out.push([&MARK[..], &VERSION.to_be_bytes(), &[0; 4]].concat());
                    count = None;
                }
                let record = out.last_mut().expect("one was just added");
                let counted = *count.get_or_insert_with(|| {
                    record.extend([*at, *len, *crc, 0].iter().flat_map(|n| n.to_be_bytes()));
                    record.len() - 4
                });
                let n = u32_at(record, counted).unwrap_or(0) + 1;
                record[counted..counted + 4].copy_from_slice(&n.to_be_bytes());
                record.extend((run[0].0 as u32).to_be_bytes());
                record.extend((text.len() as u16).to_be_bytes());
                record.extend(text.bytes());
            }
        }
        for record in &mut out {
            let crc = checksum(&record[HEAD..]);
            record[HEAD - 4..HEAD].copy_from_slice(&crc.to_be_bytes());
        }
        out
    }
}

/// What the records of a file say.
#[derive(Default)]
pub(crate) struct Recorded<'a> {
    /// By a block's place: its length, its checksum, its characters.
    blocks: HashMap<usize, (u32, u32, Chars)>,
    /// Where the first record is. What comes before it was written with it; blocks after it are of a
    /// program that changed the file later.
    at: Option<usize>,
    /// The blocks before the record, each with its place and its kind.
    before: Vec<(usize, u16, &'a [u8])>,
    /// The paragraphs of those, for `moved`.
    paragraphs: OnceCell<HashMap<Vec<u8>, Option<Chars>>>,
}

fn u32_at(d: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_be_bytes(d.get(at..at + 4)?.try_into().ok()?))
}

impl<'a> Recorded<'a> {
    /// Goes through a file's blocks, each with its place, its kind and its content.
    pub fn find(blocks: impl Iterator<Item = (usize, u16, &'a [u8])>) -> Recorded<'a> {
        let mut out = Recorded::default();
        for (at, kind, content) in blocks {
            if content.starts_with(MARK) {
                // One that is damaged says nothing.
                for (block, len, crc, chars) in parse(content).unwrap_or_default() {
                    let known = out.blocks.entry(block).or_insert((len, crc, Vec::new()));
                    let last = known.2.last().map(|c| c.0);
                    if (known.0, known.1) == (len, crc) && last < chars.first().map(|c| c.0) {
                        known.2.extend(chars);
                    }
                    out.at.get_or_insert(at);
                }
            } else if out.at.is_none() {
                out.before.push((at, kind, content));
            }
        }
        out
    }

    /// The blocks of a kind that were written with the record.
    pub fn before(&self, kind: u16) -> impl Iterator<Item = (usize, &'a [u8])> {
        self.before.iter().filter(move |b| b.1 == kind).map(|b| (b.0, b.2))
    }

    /// Whether the block at `at` was written after the record, by another program.
    pub fn is_later(&self, at: usize) -> bool {
        self.at.is_some_and(|record| at > record)
    }

    /// The characters of the block at `at`, if it is still as it was when they were recorded.
    pub fn chars(&self, at: usize, content: &[u8]) -> Chars {
        match self.blocks.get(&at) {
            Some((len, crc, chars)) if *len as usize == content.len() && *crc == checksum(content) => {
                chars.iter().filter(|(i, c)| may_be(content, *i, *c)).copied().collect()
            }
            _ => Vec::new(),
        }
    }

    /// The characters of a block of text. One that another program wrote later gets those of its
    /// paragraphs that are as they were in some block before the record.
    pub fn text(&self, at: usize, content: &[u8]) -> Chars {
        if !self.is_later(at) {
            return self.chars(at, content);
        }
        let known = self.paragraphs.get_or_init(|| self.known());
        let mut out = Vec::new();
        for (bytes, places) in paragraphs(content) {
            if let Some(Some(chars)) = known.get(&bytes) {
                out.extend(chars.iter().map(|&(i, c)| (places[i], c)));
            }
        }
        out
    }

    /// The paragraphs of the text before the record that can be known again: they have eight characters
    /// or more beside the ones that are asked for, and there are no two that differ in those alone.
    fn known(&self) -> HashMap<Vec<u8>, Option<Chars>> {
        let mut known: HashMap<Vec<u8>, Option<Chars>> = HashMap::new();
        for (at, content) in self.before(kind::TEXT) {
            let chars = self.chars(at, content);
            let mut chars = chars.iter().peekable();
            for (bytes, places) in paragraphs(content) {
                let mut own = Vec::new();
                for (i, &place) in places.iter().enumerate() {
                    while chars.next_if(|(at, _)| *at < place).is_some() {}
                    if let Some(&(_, c)) = chars.next_if(|(at, _)| *at == place) {
                        // A sign of Symbol's is there without being asked for.
                        if matches!(bytes[i], b'?' | 0xdb) {
                            own.push((i, c));
                        }
                    }
                }
                if !bytes.iter().any(|b| matches!(b, b'?' | 0xdb)) || bytes.len() < own.len() + 8 {
                    continue;
                }
                known
                    .entry(bytes)
                    .and_modify(|there| {
                        if there.as_ref() != Some(&own) {
                            *there = None;
                        }
                    })
                    .or_insert(Some(own));
            }
        }
        known
    }
}

/// Whether `c` can be what the byte at `at` stands for: a character that a byte cannot tell, and none
/// of those that WriteThen keeps markers, fields and pictures as.
fn may_be(content: &[u8], at: usize, c: char) -> bool {
    let byte = match content.get(at) {
        Some(&record::ESCAPE) => content.get(at + 1).map(|low| 0xf0 | low),
        byte => byte.copied(),
    };
    let fits = |byte: u8| byte == mac_roman::encode_char(c).unwrap_or(b'?') || mac_roman::is_sign(byte, c);
    !c.is_ascii() && !special::is_private(c) && byte.is_some_and(fits)
}

/// The blocks that a record describes. None if it is damaged or of a version not known.
fn parse(content: &[u8]) -> Option<Vec<(usize, u32, u32, Chars)>> {
    if u32_at(content, 16)? != VERSION || u32_at(content, 20)? != checksum(&content[HEAD..]) {
        return None;
    }
    let mut out = Vec::new();
    let mut at = HEAD;
    while at < content.len() {
        let [place, len, crc, runs] = [0, 4, 8, 12].map(|i| u32_at(content, at + i));
        at += BLOCK_HEAD;
        let mut chars: Chars = Vec::new();
        for _ in 0..runs? {
            let from = u32_at(content, at)? as usize;
            let size = usize::from(u16::from_be_bytes(content.get(at + 4..at + 6)?.try_into().ok()?));
            at += RUN_HEAD;
            let text = std::str::from_utf8(content.get(at..at + size)?).ok()?;
            at += size;
            // No block is that long.
            if from > 0x7fff_ffff || chars.last().is_some_and(|(last, _)| *last >= from) {
                return None;
            }
            chars.extend(text.chars().enumerate().map(|(i, c)| (from + i, c)));
        }
        out.push((place? as usize, len?, crc?, chars));
    }
    Some(out)
}

/// The paragraphs of a WriteNow 4 text block: the bytes of each without its formats, and where in the
/// block each of them is. Of a picture there is only that it is there, and a table's records go too: a
/// cell's paragraphs are like others.
fn paragraphs(text: &[u8]) -> Vec<(Vec<u8>, Vec<usize>)> {
    let mut out = vec![(Vec::new(), Vec::new())];
    let mut at = 0;
    while let Some(&b) = text.get(at) {
        let start = at;
        at += 1;
        let kept = match b {
            b'\r' => {
                out.push(Default::default());
                continue;
            }
            record::ESCAPE => {
                at += 1;
                start..at
            }
            record::FIRST_START.. => {
                at += text[at..].iter().position(|&b| b == record::END).map_or(text.len(), |n| n + 1);
                match b {
                    record::CHAR | record::PARA | record::TABLE => continue,
                    record::GRAPHIC => start..start + 1,
                    _ => start..at,
                }
            }
            _ => start..at,
        };
        let (bytes, places) = out.last_mut().expect("there is always one");
        for i in kept {
            if let Some(&b) = text.get(i) {
                bytes.push(b);
                places.push(i);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;
