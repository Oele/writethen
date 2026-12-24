//! The room between paragraphs in a WriteNow document (spec/file-format.md, "The space between paragraphs").
//!
//! WriteNow has no such thing. So the file has it beside the text, in a block of WriteThen's own that WriteNow
//! leaves alone, as it has the characters that Mac OS Roman lacks (`unicode.rs`). A block of text or the style
//! sheet is described by its place and its checksum, and its paragraphs and styles by their numbers in it. What
//! another program wrote later is compared with the text as it was, paragraph by paragraph.

use std::cell::OnceCell;
use std::collections::HashMap;
use std::ops::Range;

use crate::format::Room;
use crate::unicode::{Piece, checksum, paragraphs, u32_at};
use crate::units::Twips;
use crate::wn::kind;

/// What a record starts with, and its version.
const MARK: &[u8; 16] = b"WriteThenSpacing";
const VERSION: u32 = 1;
/// The mark, the version and the checksum of what follows them.
const HEAD: usize = 24;
/// Before a block's stretches: where the block is, its length, its checksum, how many stretches follow.
const BLOCK_HEAD: usize = 16;
/// A stretch: its first number, how many there are, the room above and below, and a word of flags.
const STRETCH: usize = 14;
const NONE_BETWEEN: u16 = 1;

/// The room of a paragraph that is new, until the document is there to tell what it gets
/// (`Document::give_new_rooms`).
pub(crate) const UNKNOWN: Room = Room { above: Twips(i32::MIN), below: Twips(0), none_between: false };

/// The rooms of a block: in a text by the place of a paragraph's mark or of the record a table begins with, in a
/// style sheet by a style's number. Only those that are not nothing, in order.
pub(crate) type Rooms = Vec<(usize, Room)>;

/// The rooms a record has for a block, by number.
type Stretches = Vec<(Range<usize>, Room)>;

/// The blocks written so far that have rooms.
#[derive(Default)]
pub(crate) struct Written(Vec<(u32, u32, u32, Stretches)>);

impl Written {
    /// Notes the rooms of the text at `at`.
    pub fn text(&mut self, at: u32, content: &[u8], rooms: &[(usize, Room)]) {
        if rooms.is_empty() {
            return;
        }
        let pieces = paragraphs(content);
        let mut n = 0;
        let numbers = rooms.iter().filter_map(|&(place, room)| {
            n += pieces[n..].iter().position(|piece| piece.at == place)?;
            Some((n, room))
        });
        self.numbered(at, content, numbers);
    }

    /// Notes the rooms of a block's parts by their numbers, in order.
    pub fn numbered(&mut self, at: u32, content: &[u8], rooms: impl Iterator<Item = (usize, Room)>) {
        let mut stretches: Stretches = Vec::new();
        for (n, room) in rooms.filter(|r| r.1 != Room::default()) {
            match stretches.last_mut() {
                Some((numbers, same)) if numbers.end == n && *same == room => numbers.end += 1,
                _ => stretches.push((n..n + 1, room)),
            }
        }
        if !stretches.is_empty() {
            self.0.push((at, content.len() as u32, checksum(content), stretches));
        }
    }

    /// The records, none longer than `most`; none at all if there is no room between any paragraphs.
    pub fn records(&self, most: usize) -> Vec<Vec<u8>> {
        let mut out: Vec<Vec<u8>> = Vec::new();
        for (at, len, crc, stretches) in &self.0 {
            let mut left = stretches.as_slice();
            while !left.is_empty() {
                let full = |r: &Vec<u8>| r.len() + BLOCK_HEAD + STRETCH > most;
                if out.last().is_none_or(full) {
                    out.push([&MARK[..], &VERSION.to_be_bytes(), &[0; 4]].concat());
                }
                let record = out.last_mut().expect("one was just added");
                let (now, later) =
                    left.split_at(left.len().min((most - record.len() - BLOCK_HEAD) / STRETCH));
                record.extend([*at, *len, *crc, now.len() as u32].iter().flat_map(|n| n.to_be_bytes()));
                for (numbers, room) in now {
                    let flags = if room.none_between { NONE_BETWEEN } else { 0 };
                    record.extend((numbers.start as u32).to_be_bytes());
                    record.extend((numbers.len() as u32).to_be_bytes());
                    for n in [word(room.above), word(room.below), flags] {
                        record.extend(n.to_be_bytes());
                    }
                }
                left = later;
            }
        }
        for record in &mut out {
            let crc = checksum(&record[HEAD..]);
            record[HEAD - 4..HEAD].copy_from_slice(&crc.to_be_bytes());
        }
        out
    }
}

fn word(room: Twips) -> u16 {
    room.clamp(Twips(0), Room::MOST).0 as u16
}

/// What the records of a file say.
#[derive(Default)]
pub(crate) struct Recorded<'a> {
    /// By a block's place: its length, its checksum, its rooms.
    blocks: HashMap<usize, (u32, u32, Stretches)>,
    /// Where the first record is. What comes before it was written with it; blocks after it are of a program
    /// that changed the file later.
    at: Option<usize>,
    /// The blocks before the record, each with its place and its kind.
    before: Vec<(usize, u16, &'a [u8])>,
    /// The texts of those, for what was written later.
    known: OnceCell<Known>,
}

impl<'a> Recorded<'a> {
    /// Goes through a file's blocks, each with its place, its kind and its content.
    pub fn find(blocks: impl Iterator<Item = (usize, u16, &'a [u8])>) -> Recorded<'a> {
        let mut out = Recorded::default();
        for (at, kind, content) in blocks {
            if content.starts_with(MARK) {
                // One that is damaged says nothing.
                for (block, len, crc, stretches) in parse(content).unwrap_or_default() {
                    let known = out.blocks.entry(block).or_insert((len, crc, Vec::new()));
                    let last = known.2.last().map_or(0, |s| s.0.end);
                    if (known.0, known.1) == (len, crc)
                        && stretches.first().is_some_and(|s| s.0.start >= last)
                    {
                        known.2.extend(stretches);
                    }
                    out.at.get_or_insert(at);
                }
            } else if out.at.is_none() {
                out.before.push((at, kind, content));
            }
        }
        if out.at.is_none() {
            out.before = Vec::new();
        }
        out
    }

    fn is_later(&self, at: usize) -> bool {
        self.at.is_some_and(|record| at > record)
    }

    /// What is recorded of the block at `at`, if it is still as it was then.
    fn stretches(&self, at: usize, content: &[u8]) -> &[(Range<usize>, Room)] {
        match self.blocks.get(&at) {
            Some((len, crc, own)) if *len as usize == content.len() && *crc == checksum(content) => own,
            _ => &[],
        }
    }

    /// The rooms of a block of text, by the places in it. In one that another program wrote later they are those
    /// of the paragraphs that are as they were; what is new has [`UNKNOWN`].
    pub fn text(&self, at: usize, content: &[u8]) -> Rooms {
        if self.is_later(at) {
            let known = self.known.get_or_init(|| self.known());
            let pieces = pieces(content);
            let rooms = known.rooms(&pieces.iter().map(|piece| &piece.bytes[..]).collect::<Vec<_>>());
            let some = pieces.iter().zip(rooms).filter(|(_, room)| *room != Room::default());
            return some.map(|(piece, room)| (piece.at, room)).collect();
        }
        let stretches = self.stretches(at, content);
        if stretches.is_empty() {
            return Rooms::new();
        }
        let pieces = pieces(content);
        numbered(stretches, pieces.len()).map(|(n, room)| (pieces[n].at, room)).collect()
    }

    /// The rooms of the styles in the style sheet at `at`, by number. In one that was written later they are those
    /// of the styles that are there under the number and the name they had: `names` gives a sheet's.
    pub fn styles<'n>(
        &self,
        (at, content): (usize, &'n [u8]),
        names: impl Fn(&'n [u8]) -> Vec<&'n [u8]>,
    ) -> Rooms
    where
        'a: 'n,
    {
        let count = names(content).len();
        if !self.is_later(at) {
            return numbered(self.stretches(at, content), count).collect();
        }
        let sheets = self.before.iter().filter(|(_, kind, _)| *kind == kind::STYLES);
        let of = sheets.flat_map(|&(at, _, before)| {
            let (old, new) = (names(before), names(content));
            let rooms = numbered(self.stretches(at, before), old.len().min(count));
            rooms.filter(|&(n, _)| old[n] == new[n]).collect::<Vec<_>>()
        });
        let mut rooms: Rooms = of.collect();
        rooms.sort_by_key(|r| r.0);
        rooms.dedup_by_key(|r| r.0);
        rooms
    }

    fn known(&self) -> Known {
        let mut known = Known::default();
        for &(at, _, content) in self.before.iter().filter(|(_, kind, _)| *kind == kind::TEXT) {
            let first = known.pieces.len();
            known.pieces.extend(pieces(content).into_iter().map(|piece| (piece.bytes, Room::default())));
            known.blocks.push(first..known.pieces.len());
            for (n, room) in numbered(self.stretches(at, content), known.pieces.len() - first) {
                known.pieces[first + n].1 = room;
            }
        }
        for (n, (bytes, room)) in known.pieces.iter().enumerate() {
            let entry = known.there.entry(bytes.clone());
            entry.and_modify(|e| *e = (usize::MAX, e.1.filter(|r| r == room))).or_insert((n, Some(*room)));
        }
        known
    }
}

/// The numbers below `count` that stretches have, each with its room.
fn numbered(stretches: &[(Range<usize>, Room)], count: usize) -> impl Iterator<Item = (usize, Room)> {
    stretches
        .iter()
        .flat_map(move |(numbers, room)| (numbers.start..numbers.end.min(count)).map(move |n| (n, *room)))
}

/// The paragraphs and tables of a text; its last mark ends the last one.
fn pieces(text: &[u8]) -> Vec<Piece> {
    let mut pieces = paragraphs(text);
    pieces.pop();
    pieces
}

/// The paragraphs and tables of a text that was changed since, as they were.
#[derive(Default)]
struct Known {
    /// Their bytes without formats, one block of them after the other.
    pieces: Vec<(Vec<u8>, Room)>,
    blocks: Vec<Range<usize>>,
    /// By those bytes: the only one that has them, or `usize::MAX`, and the room that all with them have.
    there: HashMap<Vec<u8>, (usize, Option<Room>)>,
}

impl Known {
    /// The rooms of a block that is made of `new` now.
    ///
    /// A paragraph that is there once, now as before, is that one. From there on the ones beside it are known,
    /// also short and empty ones, as long as they are the same. Those between two of them were changed where
    /// they are: they have the rooms of as many that were there, or the one that all of those had. Any other has
    /// what all had that are like it, or [`UNKNOWN`].
    fn rooms(&self, new: &[&[u8]]) -> Vec<Room> {
        let mut times: HashMap<&[u8], usize> = HashMap::new();
        new.iter().for_each(|bytes| *times.entry(bytes).or_default() += 1);
        let once = |bytes: &&[u8]| {
            let known = self.there.get(*bytes).filter(|e| e.0 != usize::MAX && times[*bytes] == 1);
            known.map(|e| e.0)
        };
        let mut was: Vec<Option<usize>> = new.iter().map(once).collect();
        let same = |n: usize, old: Option<usize>| {
            old.filter(|&old| self.pieces.get(old).is_some_and(|(bytes, _)| bytes == new[n]))
        };
        for n in 1..new.len() {
            was[n] = was[n].or_else(|| same(n, was[n - 1].map(|old| old + 1)));
        }
        for n in (1..new.len()).rev() {
            was[n - 1] = was[n - 1].or_else(|| same(n - 1, was[n].and_then(|old| old.checked_sub(1))));
        }
        let mut rooms = Vec::with_capacity(new.len());
        while rooms.len() < new.len() {
            let from = rooms.len();
            if let Some(old) = was[from] {
                rooms.push(self.pieces[old].1);
                continue;
            }
            let to = (from..new.len()).find(|&n| was[n].is_some()).unwrap_or(new.len());
            let old = self.between(from.checked_sub(1).and_then(|n| was[n]), was.get(to).copied().flatten());
            let one = old.first().filter(|first| old.iter().all(|piece| piece.1 == first.1)).map(|p| p.1);
            let like = |bytes: &[u8]| self.there.get(bytes).and_then(|e| e.1);
            rooms.extend((from..to).map(|n| match old.get(n - from).filter(|_| old.len() == to - from) {
                Some(changed) => changed.1,
                None => like(new[n]).or(one).unwrap_or(UNKNOWN),
            }));
        }
        rooms
    }

    /// Those there were between the one at `before` and the one at `after`, or from a block's start or to its end
    /// where there is none.
    fn between(&self, before: Option<usize>, after: Option<usize>) -> &[(Vec<u8>, Room)] {
        let block = |of: usize| self.blocks.get(self.blocks.partition_point(|block| block.end <= of));
        let ends = match (before, after) {
            (Some(before), Some(after)) => Some((before + 1, after)),
            (None, Some(after)) => block(after).map(|block| (block.start, after)),
            (Some(before), None) => block(before).map(|block| (before + 1, block.end)),
            (None, None) => None,
        };
        // None if they were in another order.
        ends.and_then(|(from, to)| self.pieces.get(from..to)).unwrap_or_default()
    }
}

/// The blocks that a record describes. None if it is damaged or of a version not known.
fn parse(content: &[u8]) -> Option<Vec<(usize, u32, u32, Stretches)>> {
    if u32_at(content, 16)? != VERSION || u32_at(content, 20)? != checksum(&content[HEAD..]) {
        return None;
    }
    let mut out = Vec::new();
    let mut at = HEAD;
    while at < content.len() {
        let [place, len, crc, count] = [0, 4, 8, 12].map(|i| u32_at(content, at + i));
        at += BLOCK_HEAD;
        let mut stretches = Stretches::new();
        for _ in 0..count? {
            let stretch = content.get(at..at + STRETCH)?;
            at += STRETCH;
            let (from, count) = (u32_at(stretch, 0)? as usize, u32_at(stretch, 4)? as usize);
            if stretches.last().is_some_and(|(before, _)| before.end > from) {
                return None;
            }
            let word = |i: usize| u16::from_be_bytes([stretch[i], stretch[i + 1]]);
            let room = |i: usize| Twips(i32::from(word(i))).min(Room::MOST);
            let none_between = word(12) & NONE_BETWEEN != 0;
            stretches.push((
                from..from.saturating_add(count),
                Room { above: room(8), below: room(10), none_between },
            ));
        }
        out.push((place? as usize, len?, crc?, stretches));
    }
    Some(out)
}

#[cfg(test)]
mod tests;
