//! The ZIP file that a .docx is: a list of files, its parts, most of them deflated.
//!
//! As much of ZIP as such files use (ECMA-376 part 2, annex B): no parts of a file over several disks, no
//! passwords, no other ways to compress. A file whose list of contents is missing, because it was cut off, is
//! read by the heads that its parts have themselves.

use std::collections::HashMap;

use miniz_oxide::deflate::compress_to_vec;
use miniz_oxide::inflate::decompress_to_vec_with_limit;

use crate::unicode::checksum;

/// What comes after this many parts is left out.
const MOST_PARTS: usize = 65_535;
/// A part may be this many times as large as it is in the file, after the first so many bytes. Text with all
/// that Word says about it is up to some forty times as large; files made to fill a computer's memory, a
/// thousand times.
const MOST_TIMES: usize = 200;
const FREE: usize = 4 << 20;
/// No part is larger than this, whatever it is in the file.
const LARGEST: usize = 256 << 20;

const LOCAL: &[u8] = b"PK\x03\x04";
const CENTRAL: &[u8] = b"PK\x01\x02";
const END: &[u8] = b"PK\x05\x06";
/// The sizes are behind the part.
const SIZES_AFTER: u16 = 8;
const PASSWORD: u16 = 1;
const STORED: u16 = 0;
const DEFLATED: u16 = 8;
/// How well the parts are compressed, of 10.
const LEVEL: u8 = 6;

/// A part as the file has it.
struct Entry {
    name: String,
    flags: u16,
    method: u16,
    crc: u32,
    /// How long it is in the file; None if only its own head is there and does not say so.
    packed: Option<usize>,
    /// Where its head starts.
    at: usize,
}

pub(crate) struct Zip<'a> {
    data: &'a [u8],
    entries: Vec<Entry>,
    /// Their places by their names; of two with one name the first.
    places: HashMap<String, usize>,
    /// The list of contents was missing.
    pub(crate) mended: bool,
}

/// What is in a part.
pub(crate) struct Part {
    pub(crate) bytes: Vec<u8>,
    /// Whether it is all there and as it was written.
    pub(crate) whole: bool,
}

pub(crate) fn is_zip(data: &[u8]) -> bool {
    data.starts_with(LOCAL)
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at.checked_add(2)?)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at.checked_add(4)?)?.try_into().ok()?))
}

/// The name of a part, as the names in other parts are compared with it: they begin at the package's root, and
/// capitals make no difference.
pub(crate) fn plain_name(name: &str) -> String {
    name.trim_start_matches('/').replace('\\', "/").to_ascii_lowercase()
}

impl<'a> Zip<'a> {
    /// None if it is no ZIP file.
    pub(crate) fn open(data: &'a [u8]) -> Option<Zip<'a>> {
        if !is_zip(data) {
            return None;
        }
        let listed = listed(data).filter(|e| !e.is_empty());
        let mended = listed.is_none();
        let entries = listed.unwrap_or_else(|| found(data));
        let mut places = HashMap::with_capacity(entries.len());
        for (i, entry) in entries.iter().enumerate() {
            places.entry(entry.name.clone()).or_insert(i);
        }
        Some(Zip { data, entries, places, mended })
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.places.contains_key(name)
    }

    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(|e| e.name.as_str())
    }

    /// Whether a part needs a password.
    pub(crate) fn is_locked(&self) -> bool {
        self.entries.iter().any(|e| e.flags & PASSWORD != 0)
    }

    /// A part by its name; None if there is none, or it cannot be read at all.
    pub(crate) fn part(&self, name: &str) -> Option<Part> {
        let entry = &self.entries[*self.places.get(&plain_name(name))?];
        let head = self.data.get(entry.at..).filter(|d| d.starts_with(LOCAL))?;
        let start = 30 + usize::from(u16_at(head, 26)?) + usize::from(u16_at(head, 28)?);
        let rest = head.get(start..)?;
        let packed = &rest[..entry.packed.unwrap_or(rest.len()).min(rest.len())];
        if entry.flags & PASSWORD != 0 {
            return None;
        }
        let (bytes, whole) = match entry.method {
            STORED => (packed.to_vec(), entry.packed == Some(packed.len())),
            DEFLATED => {
                let most = packed.len().saturating_mul(MOST_TIMES).saturating_add(FREE).min(LARGEST);
                match decompress_to_vec_with_limit(packed, most) {
                    Ok(bytes) => (bytes, true),
                    // What there is of it.
                    Err(error) => (error.output, false),
                }
            }
            _ => return None,
        };
        let whole = whole && (entry.packed.is_none() || checksum(&bytes) == entry.crc);
        Some(Part { bytes, whole })
    }
}

/// The parts by the list at the file's end.
fn listed(data: &[u8]) -> Option<Vec<Entry>> {
    // A note of up to 65535 bytes may stand behind the end's record.
    let from = data.len().saturating_sub(22 + 0xffff);
    let tail = &data[from..];
    let end = from + tail.windows(4).rposition(|w| w == END)?;
    let count = usize::from(u16_at(data, end + 10)?);
    // Files of more than four gigabytes say it elsewhere, and so do some programs whatever the size: then the
    // list is the one that starts with the first part.
    let mut at = u32_at(data, end + 16)? as usize;
    if !data.get(at..)?.starts_with(CENTRAL) {
        at = data.windows(4).position(|w| w == CENTRAL)?;
    }
    let mut entries = Vec::new();
    while entries.len() < MOST_PARTS && (count == 0xffff || entries.len() < count) {
        let Some(record) = data.get(at..).filter(|d| d.starts_with(CENTRAL)) else { break };
        let lengths = [28, 30, 32].map(|i| u16_at(record, i).map(usize::from));
        let [Some(name), Some(extra), Some(note)] = lengths else { break };
        let Some(bytes) = record.get(46..46 + name) else { break };
        entries.push(Entry {
            name: plain_name(&String::from_utf8_lossy(bytes)),
            flags: u16_at(record, 8)?,
            method: u16_at(record, 10)?,
            crc: u32_at(record, 16)?,
            packed: Some(u32_at(record, 20)? as usize),
            at: u32_at(record, 42)? as usize,
        });
        at += 46 + name + extra + note;
    }
    // A list that was cut off is no better than none.
    (entries.len() == count || count == 0xffff).then_some(entries)
}

/// The parts by their own heads.
fn found(data: &[u8]) -> Vec<Entry> {
    let mut entries = Vec::new();
    let mut at = 0;
    while entries.len() < MOST_PARTS
        && let Some(next) = data.get(at..).and_then(|d| d.windows(4).position(|w| w == LOCAL))
    {
        at += next;
        let head = &data[at..];
        let word = |i| u16_at(head, i);
        let (Some(flags), Some(method), Some(crc), Some(packed), Some(name)) =
            (word(6), word(8), u32_at(head, 14), u32_at(head, 18), word(26))
        else {
            break;
        };
        let Some(bytes) = head.get(30..30 + usize::from(name)) else { break };
        let packed = (flags & SIZES_AFTER == 0).then_some(packed as usize);
        entries.push(Entry {
            name: plain_name(&String::from_utf8_lossy(bytes)),
            flags,
            method,
            crc,
            packed,
            at,
        });
        at += 30 + usize::from(name);
        // What is in a part may look like a head.
        at = at.saturating_add(packed.unwrap_or(0)).min(data.len());
    }
    entries
}

/// Makes a ZIP file. All its parts have the same date, the first there is, so that the same document gives the
/// same file.
#[derive(Default)]
pub(crate) struct ZipWriter {
    out: Vec<u8>,
    list: Vec<u8>,
    count: u16,
}

impl ZipWriter {
    /// Adds a part, deflated if that makes it smaller.
    pub(crate) fn add(&mut self, name: &str, data: &[u8]) {
        let deflated = compress_to_vec(data, LEVEL);
        let (method, packed) =
            if deflated.len() < data.len() { (DEFLATED, &deflated[..]) } else { (STORED, data) };
        // Version 2.0, whose names are in ASCII; the first of January 1980.
        let mut fields = Vec::with_capacity(26);
        for n in [20, 0, method, 0, 0x21] {
            fields.extend(n.to_le_bytes());
        }
        for n in [checksum(data), packed.len() as u32, data.len() as u32] {
            fields.extend(n.to_le_bytes());
        }
        fields.extend((name.len() as u16).to_le_bytes());
        fields.extend([0, 0]);
        let at = self.out.len() as u32;
        self.out.extend(LOCAL);
        self.out.extend(&fields);
        self.out.extend(name.as_bytes());
        self.out.extend(packed);
        self.list.extend(CENTRAL);
        self.list.extend([20, 0]);
        self.list.extend(&fields);
        self.list.extend([0; 10]);
        self.list.extend(at.to_le_bytes());
        self.list.extend(name.as_bytes());
        self.count += 1;
    }

    pub(crate) fn finish(mut self) -> Vec<u8> {
        let at = self.out.len() as u32;
        self.out.extend(&self.list);
        self.out.extend(END);
        self.out.extend([0; 4]);
        self.out.extend(self.count.to_le_bytes());
        self.out.extend(self.count.to_le_bytes());
        self.out.extend((self.list.len() as u32).to_le_bytes());
        self.out.extend(at.to_le_bytes());
        self.out.extend([0, 0]);
        self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn two_parts() -> Vec<u8> {
        let mut zip = ZipWriter::default();
        zip.add("[Content_Types].xml", b"<Types/>");
        zip.add("word/document.xml", &b"alpha bravo ".repeat(1000));
        zip.finish()
    }

    #[test]
    fn what_is_written_reads_back() {
        let file = two_parts();
        assert!(file.len() < 600);
        let zip = Zip::open(&file).unwrap();
        assert!(!zip.mended && !zip.is_locked());
        assert_eq!(zip.names().collect::<Vec<_>>(), ["[content_types].xml", "word/document.xml"]);
        let part = zip.part("/word/Document.xml").unwrap();
        assert!(part.whole && part.bytes == b"alpha bravo ".repeat(1000));
        assert_eq!(zip.part("[Content_Types].xml").unwrap().bytes, b"<Types/>");
        assert!(zip.part("word/styles.xml").is_none());
        assert!(Zip::open(b"PK").is_none() && Zip::open(b"").is_none());
    }

    #[test]
    fn a_file_that_was_cut_off_is_read_by_its_parts() {
        let file = two_parts();
        let list = file.windows(4).position(|w| w == CENTRAL).unwrap();
        let zip = Zip::open(&file[..list + 60]).unwrap();
        assert!(zip.mended);
        assert_eq!(zip.part("word/document.xml").unwrap().bytes.len(), 12_000);
        let cut = Zip::open(&file[..list - 10]).unwrap();
        let part = cut.part("word/document.xml").unwrap();
        assert!(!part.whole && part.bytes.starts_with(b"alpha"));
        // A letter that is another one in the file.
        let mut wrong = file.clone();
        let at = wrong.windows(8).position(|w| w == b"<Types/>").unwrap();
        wrong[at + 1] = b'X';
        assert!(!Zip::open(&wrong).unwrap().part("[content_types].xml").unwrap().whole);
    }

    /// A small file that would fill the memory is read as far as a real one could go.
    #[test]
    fn a_part_is_not_larger_than_it_can_be() {
        let mut zip = ZipWriter::default();
        zip.add("a", &vec![b'a'; 100 << 20]);
        let file = zip.finish();
        assert!(file.len() < 200_000);
        let part = Zip::open(&file).unwrap().part("a").unwrap();
        assert!(!part.whole && part.bytes.len() < 40 << 20, "{}", part.bytes.len());
    }
}
