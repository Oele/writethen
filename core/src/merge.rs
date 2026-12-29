//! File ▸ Merge… (spec/merge.md, experiments MG1 to MG4): a form letter, whose commands and field
//! names stand between « and », and a data document make one document with a letter for each
//! record.

use crate::document::{Attached, Break, Document, Marks, Pages, Position, Story, special};
use crate::layout::Metrics;
use crate::print::{Home, Part};
use crate::session::{Habits, MARKERS_ONLY_IN_TEXT, document_put_in, slot};
use crate::words::Language;

/// The fields of the data document's records (MG1).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Data {
    names: Vec<String>,
    records: Vec<Vec<String>>,
}

impl Data {
    /// The names the Merge Helper has: in lower case, and without those that are empty (MG4
    /// names).
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.names.iter().map(String::as_str).filter(|name| !name.is_empty())
    }

    /// Reads the main text: a record to a paragraph, the first with the fields' names; `None` when
    /// it holds no names. Tabs and commas part the fields, also both in one record, and the
    /// spaces around a field do not count. Where the names have neither, semicolons do it: Excel writes such a list
    /// where numbers have a comma. A field in quotation marks, straight or curly, may hold
    /// tabs, commas and paragraph ends, and "" for a mark. Empty paragraphs are no records. The markers of
    /// a header and a footer, which most documents of other programs start with, are no part of a name; nor
    /// are notes and pictures, which do not come along (MG6 notedata, notename).
    pub fn read(document: &Document) -> Option<Data> {
        let stands_for_more = |c| (special::FOOTNOTE..=special::GRAPHIC).contains(&c);
        let text = document.body.text().replace(stands_for_more, "");
        let first = text.split('\r').find(|p| !p.is_empty()).unwrap_or_default();
        let semicolons = first.contains(';') && !first.contains(['\t', ',']);
        let parts = |c: char| if semicolons { c == ';' } else { matches!(c, '\t' | ',') };
        let mut records = Vec::new();
        let mut chars = text.chars().peekable();
        let mut record = Vec::new();
        while chars.peek().is_some() {
            while chars.next_if_eq(&' ').is_some() {}
            let mut field = String::new();
            let quoted = chars.next_if(|&c| is_quote(c)).is_some();
            let mut open = quoted;
            while let Some(&c) = chars.peek() {
                if open {
                    chars.next();
                    if !is_quote(c) || chars.next_if(|&c| is_quote(c)).is_some() {
                        field.push(c);
                    } else {
                        open = false;
                    }
                } else if parts(c) || c == '\r' {
                    break;
                } else {
                    chars.next();
                    if !quoted {
                        field.push(c);
                    }
                }
            }
            record.push(if quoted { field } else { field.trim_end_matches(' ').to_owned() });
            let ends = !chars.next().is_some_and(parts);
            if ends {
                let record = std::mem::take(&mut record);
                if record.len() > 1 || !record[0].is_empty() {
                    records.push(record);
                }
            }
        }
        if !record.is_empty() {
            // The text ends in what parts two fields: an empty one follows.
            record.push(String::new());
            records.push(record);
        }
        let mut records = records.into_iter();
        let names = records.next()?.iter().map(|name| name.to_lowercase()).collect();
        Some(Data { names, records: records.collect() })
    }
}

fn is_quote(c: char) -> bool {
    matches!(c, '"' | '“' | '”')
}

/// What stops a merge until the shell has done something about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Step {
    /// The merged document is ready: [`Merge::finish`] gives it.
    Done,
    /// A DATA or INCLUDE command names this document: [`Merge::provide`].
    Document { name: String, data: bool },
    /// ASK, or SET with a question mark: [`Merge::answer`]. The answer before comes selected.
    Ask { message: String, before: String },
    /// Something is wrong in the letter; the merge can go on.
    Problem(Problem),
}

/// What is wrong, in WriteNow's words. All but the last are also written into the merged document
/// where they happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    NoDocument,
    /// A document with notes, headers or footers for one of these.
    OnlyInText,
    NoData,
    NoField,
    StrayElse,
    StrayEndif,
    OpenIf,
    Operator,
}

impl Problem {
    pub fn message(self) -> &'static str {
        match self {
            Problem::NoDocument => {
                "Merge error:  Document can’t be found, is the wrong type or is already being used in the merge."
            }
            Problem::OnlyInText => MARKERS_ONLY_IN_TEXT,
            Problem::NoData => "Merge error:  No data in data document.",
            Problem::NoField => "Merge error:  Unrecognized field name.  It may be misspelled.",
            Problem::StrayElse => "Merge error:  An ELSE instruction isn’t matched by an IF instruction.",
            Problem::StrayEndif => "Merge error:  An ENDIF instruction isn’t matched by an IF instruction.",
            Problem::OpenIf => "Merge error:  An IF instruction isn’t matched by an ENDIF instruction.",
            Problem::Operator => {
                "Merge error:  Equal (=) and Not Equal (≠) are the only operators that can be used for \
                 non-numeric comparisons."
            }
        }
    }
}

/// A merge under way: [`Merge::step`] until it is done.
pub struct Merge {
    letter: Document,
    /// The records wanted, counted from 1.
    first: usize,
    last: usize,
    data: Option<Data>,
    /// The record whose fields are put in, from 0.
    record: usize,
    /// What SET and ASK gave, by name in lower case.
    set: Vec<(String, String)>,
    /// What the shell found for the names in DATA and INCLUDE.
    documents: Vec<(String, Option<Document>)>,
    answer: Option<String>,
    /// How many unknown fields within the present command have been told of.
    told: usize,
    /// The last step was a question.
    asked: bool,
    /// The letters so far.
    merged: Option<Document>,
    done: bool,
    copy: Copy,
    /// The language of its questions and of what it says is wrong.
    pub language: Language,
    pub habits: Habits,
}

/// The most documents a letter takes in. One that includes itself would never end, as it does not
/// in WriteNow when it is a text file (MG2 includeself).
const INCLUDES: usize = 1000;

/// The letter being made: a copy in which the commands are worked off from `at` on.
struct Copy {
    document: Document,
    /// How many documents INCLUDE put in.
    included: usize,
    part: Part,
    at: Position,
    /// How many IFs whose text stays are open.
    open: usize,
    /// How many of the main text's paragraphs have the table before them worked off: a table's
    /// cells have their turn at its place in the text (MG3 tablenext).
    tables: usize,
    /// The main text's `open` while a table's cells are worked off.
    outside: usize,
}

/// A command or a field: its place from « to after », and the text between them.
struct Tag {
    start: Position,
    end: Position,
    text: String,
}

/// What a tag says.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Command {
    Field(String),
    If { field: String, test: Option<(Operator, String)> },
    Else,
    Endif,
    Set { field: String, value: Value },
    Ask { field: String, value: Value },
    Data(String),
    Include(String),
    Omit,
    Next,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Value {
    Is(String),
    /// A question mark, and the message after it.
    Asked(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operator {
    Equal,
    NotEqual,
    Less,
    LessOrEqual,
    Greater,
    GreaterOrEqual,
}

/// What a merge writes into the letter where something is wrong.
fn note(problem: Problem, language: Language) -> String {
    format!(" *** {} *** ", language.say(problem.message(), ""))
}

impl Merge {
    /// A merge of the letter with the records `first` to `last`, counted from 1; without them, all.
    /// `None` when the last comes before the first: nothing happens then (MG3 rturned).
    pub fn new(letter: Document, first: Option<usize>, last: Option<usize>) -> Option<Merge> {
        let first = first.unwrap_or(1).max(1);
        let last = last.unwrap_or(usize::MAX);
        (first <= last).then(|| Merge {
            copy: Copy::of(&letter),
            letter,
            first,
            last,
            data: None,
            record: 0,
            set: Vec::new(),
            documents: Vec::new(),
            answer: None,
            told: 0,
            asked: false,
            merged: None,
            done: false,
            language: Language::default(),
            habits: Habits::default(),
        })
    }

    /// Goes on until the merge is done or needs something.
    pub fn step(&mut self, metrics: &impl Metrics) -> Step {
        self.asked = false;
        while !self.done {
            let Some(tag) = self.copy.next_tag() else {
                if let Some(step) = self.end_part(metrics) {
                    return step;
                }
                continue;
            };
            if let Some(step) = self.carry_out(&tag, metrics) {
                return step;
            }
            self.told = 0;
        }
        Step::Done
    }

    /// The document a step asked for, or `None` if there is none.
    pub fn provide(&mut self, name: &str, document: Option<Document>) {
        self.documents.push((name.to_owned(), document));
    }

    /// What was typed for [`Step::Ask`].
    pub fn answer(&mut self, text: &str) {
        self.answer = Some(text.to_owned());
    }

    /// The letters made so far, as a new document: when the merge was stopped, the one it stopped
    /// in too, with its commands from there on (MG2 stop), or as an empty page when that was at a
    /// question (askstop).
    pub fn finish(mut self) -> Document {
        if !self.done {
            if self.asked {
                self.copy.empty();
            }
            self.keep(Copy::of(&Document::default()));
        }
        self.merged.unwrap_or_default()
    }

    /// The value of a field, or of what SET or ASK gave a value.
    fn value(&self, name: &str) -> Option<String> {
        let name = name.trim_matches(' ').to_lowercase();
        if let Some(value) = self.kept(&name) {
            return Some(value.to_owned());
        }
        let data = self.data.as_ref()?;
        let i = data.names.iter().position(|n| *n == name)?;
        Some(data.records.get(self.record).and_then(|r| r.get(i)).cloned().unwrap_or_default())
    }

    /// What SET or ASK says a field is; the question comes first if there is one.
    fn said(&mut self, field: &str, value: Value) -> Result<String, Step> {
        let message = match value {
            Value::Is(value) => return Ok(value),
            Value::Asked(message) => self.with_fields(&message)?,
        };
        let name = field.trim_matches(' ').to_lowercase();
        let answer = self.answer.take();
        self.asked = answer.is_none();
        answer.ok_or_else(|| Step::Ask {
            message: if message.is_empty() {
                self.language.say(&format!("What is the value of {name}?"), "")
            } else {
                message
            },
            before: self.kept(&name).unwrap_or_default().to_owned(),
        })
    }

    /// A question or an INCLUDE's document with the values of the fields in it (MG2 askname,
    /// includenested). Commands are no fields here, and an unknown field, told of one at a
    /// time, gives nothing (asknested).
    fn with_fields(&mut self, text: &str) -> Result<String, Step> {
        let (mut out, mut unknown, mut rest) = (String::new(), 0, text);
        while let Some((before, after)) = rest.split_once('«') {
            let (name, after) = after.split_once('»').unwrap_or((after, ""));
            let value = self.value(name);
            unknown += usize::from(value.is_none());
            out += before;
            out += &value.unwrap_or_default();
            rest = after;
        }
        if self.told < unknown {
            self.told += 1;
            return Err(Step::Problem(Problem::NoField));
        }
        Ok(out + rest)
    }

    fn kept(&self, field: &str) -> Option<&str> {
        let name = field.trim_matches(' ').to_lowercase();
        self.set.iter().find(|(n, _)| *n == name).map(|(_, value)| value.as_str())
    }

    /// The document with this name; as an error whether the shell has not been asked for it.
    fn document(&self, name: &str) -> Result<Document, bool> {
        let found = self.documents.iter().find(|(n, _)| n == name).ok_or(true)?;
        found.1.clone().ok_or(false)
    }

    /// Writes what is wrong into a tag, behind the first `at` bytes of its text; the tag stays.
    fn wrong(&mut self, tag: &Tag, at: usize, problem: Problem) -> Step {
        self.told = 0;
        let at = after(tag.start, &tag.text[..at], '«'.len_utf8());
        self.copy.at = tag.end;
        let end = self.copy.story().paragraphs[tag.end.paragraph].text().len() - tag.end.offset;
        self.copy.write(at, &note(problem, self.language));
        let len = self.copy.story().paragraphs[tag.end.paragraph].text().len();
        self.copy.at.offset = len - end;
        Step::Problem(problem)
    }

    fn set(&mut self, name: &str, value: String) {
        let name = name.trim_matches(' ').to_lowercase();
        self.set.retain(|(n, _)| *n != name);
        self.set.push((name, value));
    }

    /// A record gives its fields values, also those that SET or ASK gave one (MG2 setover).
    fn go_to_record(&mut self, record: usize) {
        self.record = record;
        if let Some(data) = &self.data {
            self.set.retain(|(name, _)| !data.names.contains(name));
        }
    }

    /// The record after the last one wanted.
    fn end(&self) -> usize {
        self.last.min(self.data.as_ref().map_or(0, |d| d.records.len()))
    }

    /// The end of a story of the letter: on to the next one, or to the next letter.
    fn end_part(&mut self, metrics: &impl Metrics) -> Option<Step> {
        if self.copy.open > 0 {
            // The error comes after the IF's text, whose tag is gone (MG2 ifopen).
            self.copy.open -= 1;
            let at = self.copy.end();
            self.copy.at = self.copy.write(at, &note(Problem::OpenIf, self.language));
            return Some(Step::Problem(Problem::OpenIf));
        }
        if self.copy.next_part(metrics) {
            return None;
        }
        self.go_to_record(self.record + 1);
        // Styles that came with an included document stay.
        self.letter.styles = self.copy.document.styles.clone();
        self.keep(Copy::of(&self.letter));
        self.done = self.record >= self.end();
        None
    }

    /// Puts the letter that is ready behind the others and goes on with another.
    fn keep(&mut self, next: Copy) {
        let mut letter = std::mem::replace(&mut self.copy, next).document;
        // A break the letter itself starts with does not count (MG3 breakfirst).
        let first = &mut letter.body.paragraphs[0].break_before;
        let Some(merged) = &mut self.merged else {
            *first = Break::None;
            self.merged = Some(letter);
            return;
        };
        *first = Break::Page;
        if self.habits == Habits::Today {
            end_bands(merged, &mut letter);
        }
        merged.styles = letter.styles.clone();
        let (at, all) = (merged.body.marks(), letter.body.marks());
        let attached = letter.attached(Marks::default(), all);
        merged.attach(at, attached);
        merged.body.append(letter.body);
    }

    /// Does what a tag says and takes it out; a step if that needs something first or went wrong.
    fn carry_out(&mut self, tag: &Tag, metrics: &impl Metrics) -> Option<Step> {
        match Command::read(&tag.text) {
            Command::Field(name) => match self.value(&name) {
                Some(value) => self.copy.replace(tag, &value),
                None => return Some(self.wrong(tag, tag.text.len(), Problem::NoField)),
            },
            Command::If { field, test } => {
                let Some(value) = self.value(&field) else {
                    let at = tag.text.find(&field).unwrap_or(0) + field.len();
                    return Some(self.wrong(tag, at, Problem::NoField));
                };
                let decimal =
                    (self.habits == Habits::Today).then(|| self.language.say(".", "decimals") == ",");
                let (holds, problem) =
                    compare(&value, test, decimal.map(|comma| if comma { ',' } else { '.' }));
                self.copy.branch(tag, holds);
                return problem.map(Step::Problem);
            }
            Command::Else if self.copy.open > 0 => {
                self.copy.open -= 1;
                self.copy.skip(tag, false);
            }
            Command::Else => return Some(self.wrong(tag, tag.text.trim_end().len(), Problem::StrayElse)),
            Command::Endif if self.copy.open > 0 => {
                self.copy.open -= 1;
                self.copy.replace(tag, "");
            }
            Command::Endif => return Some(self.wrong(tag, tag.text.trim_end().len(), Problem::StrayEndif)),
            Command::Set { field, value } => {
                let asked = matches!(value, Value::Asked(_));
                // A question is put once, for all letters.
                if !asked || self.kept(&field).is_none() {
                    match self.said(&field, value) {
                        Ok(value) => self.set(&field, value),
                        Err(step) => return Some(step),
                    }
                }
                self.copy.replace(tag, "");
            }
            Command::Ask { field, value } => {
                match self.said(&field, value) {
                    Ok(value) => self.set(&field, value),
                    Err(step) => return Some(step),
                }
                self.copy.replace(tag, "");
            }
            // One data document to a merge: another DATA is passed over.
            Command::Data(_) if self.data.is_some() => self.copy.replace(tag, ""),
            Command::Data(name) => {
                let document = match self.document(&name) {
                    Ok(document) => document,
                    Err(true) => return Some(Step::Document { name, data: true }),
                    Err(false) => return Some(self.wrong(tag, tag.text.len(), Problem::NoDocument)),
                };
                let data = Data::read(&document);
                let none = data.as_ref().is_none_or(|d| d.records.is_empty());
                self.data = data;
                self.go_to_record(self.first - 1);
                if none {
                    return Some(self.wrong(tag, tag.text.len(), Problem::NoData));
                }
                self.copy.replace(tag, "");
            }
            Command::Include(name) => {
                let name = match self.with_fields(&name) {
                    Ok(name) => name,
                    Err(step) => return Some(step),
                };
                let source = match self.document(&name) {
                    Ok(document) => document,
                    Err(true) => return Some(Step::Document { name, data: false }),
                    Err(false) => return Some(self.wrong(tag, tag.text.len(), Problem::NoDocument)),
                };
                // A note, header or footer takes none in that has some of its own. WriteNow says the same, and leaves
                // out the whole letter (MG6 headinclude, noteinclude).
                let in_text = matches!(self.copy.part, Part::Body | Part::Cell(Home::Body, ..));
                if !in_text && source.body.marks() != Marks::default() {
                    return Some(self.wrong(tag, tag.text.len(), Problem::OnlyInText));
                }
                if self.copy.included == INCLUDES {
                    return Some(self.wrong(tag, tag.text.len(), Problem::NoDocument));
                }
                self.copy.included += 1;
                self.copy.replace(tag, "");
                let document = std::mem::take(&mut self.copy.document);
                let place = (self.copy.part, self.copy.at);
                self.copy.document = document_put_in(document, place, source, metrics);
                if place.0 == Part::Body {
                    self.copy.tables = place.1.paragraph + usize::from(place.1.offset > 0);
                }
            }
            Command::Omit => {
                self.go_to_record(self.record + 1);
                self.letter.styles = self.copy.document.styles.clone();
                if self.record < self.end() {
                    self.copy = Copy::of(&self.letter);
                } else {
                    // The page begun for the letter stays (MG2 omitlast).
                    self.copy.empty();
                    self.keep(Copy::of(&self.letter));
                    self.done = true;
                }
            }
            Command::Next => {
                if self.record + 1 < self.end() {
                    self.go_to_record(self.record + 1);
                    self.copy.replace(tag, "");
                } else {
                    self.copy.cut_off(tag);
                }
            }
        }
        None
    }
}

impl Copy {
    fn of(letter: &Document) -> Copy {
        let at = Position::new(0, 0);
        Copy { document: letter.clone(), included: 0, part: Part::Body, at, open: 0, tables: 0, outside: 0 }
    }

    fn story(&mut self) -> &mut Story {
        slot(&mut self.document, self.part)
    }

    /// The end of the story.
    fn end(&mut self) -> Position {
        let story = self.story();
        let last = story.paragraphs.len() - 1;
        Position::new(last, story.paragraphs[last].text().len())
    }

    /// On to the start of the next story, or back to the main text behind a table; false behind
    /// the last one.
    fn next_part(&mut self, metrics: &impl Metrics) -> bool {
        self.at = Position::new(0, 0);
        if let Part::Cell(Home::Body, p, c) = self.part {
            let table = self.document.body.paragraphs[p].table_before.as_deref_mut().expect("a table");
            if c + 1 < table.cells.len() {
                self.part = Part::Cell(Home::Body, p, c + 1);
            } else {
                crate::table::refit(table, metrics, &[]);
                (self.part, self.at) = (Part::Body, Position::new(p, 0));
                self.open = std::mem::take(&mut self.outside);
            }
            return true;
        }
        let doc = &self.document;
        // The first header and footer are the ones of pages without a marker, which stay empty.
        let headers = (1..doc.headers.len()).map(Part::Header);
        let footers = (1..doc.footers.len()).map(Part::Footer);
        let notes = (0..doc.footnotes.len()).map(Part::Footnote);
        let mut parts = std::iter::once(Part::Body).chain(headers).chain(footers).chain(notes);
        parts.find(|&p| p == self.part);
        match parts.next() {
            Some(next) => {
                self.part = next;
                true
            }
            None => false,
        }
    }

    fn tag_from(&mut self, from: Position) -> Option<Tag> {
        tag_from(self.story(), from)
    }

    fn next_tag(&mut self) -> Option<Tag> {
        let tag = self.tag_from(self.at);
        if self.part != Part::Body {
            return tag;
        }
        let paragraphs = &self.document.body.paragraphs;
        let last = tag.as_ref().map_or(paragraphs.len() - 1, |tag| tag.start.paragraph);
        let table = (self.tables..=last).find(|&p| paragraphs[p].table_before.is_some());
        self.tables = table.unwrap_or(last) + 1;
        let Some(p) = table else { return tag };
        (self.part, self.at) = (Part::Cell(Home::Body, p, 0), Position::new(0, 0));
        self.outside = std::mem::take(&mut self.open);
        self.next_tag()
    }

    /// Writes `text` at a place, in the format there; returns the place behind it.
    fn write(&mut self, at: Position, text: &str) -> Position {
        let format = self.story().paragraphs[at.paragraph].format_at(at.offset).clone();
        self.story().insert(at, text, &format)
    }

    /// Puts a value in the place of a tag, in the format of the first character behind « (MG3
    /// formats), and goes on behind it.
    fn replace(&mut self, tag: &Tag, value: &str) {
        let paragraph = &self.story().paragraphs[tag.start.paragraph];
        let format = paragraph.format_after(tag.start.offset + '«'.len_utf8()).clone();
        self.cut(tag.start, tag.end);
        self.go_to(tag.start);
        let end = self.story().insert(tag.start, value, &format);
        self.go_to(end);
    }

    /// Goes on from a place whose paragraph's table is worked off.
    fn go_to(&mut self, at: Position) {
        self.at = at;
        if self.part == Part::Body {
            self.tables = at.paragraph + 1;
        }
    }

    /// Takes out a stretch with what belongs to its markers.
    fn cut(&mut self, from: Position, to: Position) {
        let place = match self.part {
            Part::Body => Some((from.paragraph, to.paragraph, None)),
            Part::Cell(Home::Body, p, c) => Some((p, p, Some(c))),
            _ => None,
        };
        if let Some((first, last, cell)) = place {
            let within = |story: &Story, at: Position| -> Marks {
                let before =
                    if cell.is_some() { story.marks_before(at.paragraph, None) } else { Marks::default() };
                before + story.paragraphs[at.paragraph].marks_to(at.offset)
            };
            let story = self.story();
            let (start, end) = (within(story, from), within(story, to));
            let body = &self.document.body;
            let (start, end) = (body.marks_before(first, cell) + start, body.marks_before(last, cell) + end);
            self.document.detach(start, end);
        }
        self.story().delete(from, to);
    }

    /// Takes out an IF's tag, and if it does not hold what stands up to the ELSE or ENDIF of its
    /// own, too. Without an ENDIF the text stays (MG2 ifopen).
    fn branch(&mut self, tag: &Tag, holds: bool) {
        if holds {
            self.open += 1;
            self.replace(tag, "");
        } else {
            self.skip(tag, true);
        }
    }

    /// Takes out what stands from a tag up to the ENDIF of its own, or with `or_else` its ELSE.
    fn skip(&mut self, tag: &Tag, or_else: bool) {
        let mut inner = 0;
        let mut at = tag.end;
        while let Some(next) = self.tag_from(at) {
            at = next.end;
            match Command::read(&next.text) {
                Command::If { .. } => inner += 1,
                Command::Else if inner == 0 && or_else => {
                    self.open += 1;
                    self.cut(tag.start, next.end);
                    self.go_to(tag.start);
                    return;
                }
                Command::Endif if inner == 0 => {
                    self.cut(tag.start, next.end);
                    self.go_to(tag.start);
                    return;
                }
                Command::Endif => inner -= 1,
                _ => {}
            }
        }
        self.open += 1;
        self.replace(tag, "");
    }

    /// Leaves an empty letter.
    fn empty(&mut self) {
        self.part = Part::Body;
        let end = self.end();
        self.cut(Position::new(0, 0), end);
    }

    /// Takes out a tag and the rest of the story, for a NEXT without a next record. A cell's takes the rest of the
    /// letter too: labels in the cells after it would all have the last record again. WriteNow stops responding then
    /// (MG6 labels).
    fn cut_off(&mut self, tag: &Tag) {
        let end = self.end();
        self.cut(tag.start, end);
        self.go_to(tag.start);
        self.open = 0;
        let Part::Cell(Home::Body, p, c) = self.part else { return };
        let cells = self.document.body.paragraphs[p].table_before.as_ref().map_or(0, |t| t.cells.len());
        let rest = (c + 1..cells).map(|c| Part::Cell(Home::Body, p, c));
        for (part, from) in rest.map(|cell| (cell, 0)).chain([(Part::Body, p)]) {
            self.part = part;
            let end = self.end();
            self.cut(Position::new(from, 0), end);
        }
        (self.part, self.at, self.outside) = (Part::Cell(Home::Body, p, cells - 1), Position::new(0, 0), 0);
    }
}

/// A header goes on until the next one, so a letter that has none at its start would have that of the letter before,
/// with the fields of its record, up to its own: it gets an empty one there. The same for a footer.
fn end_bands(before: &Document, letter: &mut Document) {
    for (footer, marker) in [(false, special::HEADER), (true, special::FOOTER)] {
        let start = &letter.body.paragraphs[0];
        let is_band = |c: &char| [special::HEADER, special::FOOTER].contains(c);
        let own = start.text().chars().take_while(is_band).filter(|&c| c == marker).count();
        let has_own = |page: usize| (1..=own).any(|n| letter.pages(footer, n).includes(page));
        if (has_own(1) && has_own(2)) || if footer { &before.footers } else { &before.headers }.len() < 2 {
            continue;
        }
        let format = start.format_at(0).clone();
        let mut attached = Attached::default();
        let list = if footer { &mut attached.footers } else { &mut attached.headers };
        list.push((Story::header_footer(), Pages::Both));
        letter.attach(Marks::default(), attached);
        letter.body.insert(Position::new(0, 0), marker.encode_utf8(&mut [0; 4]), &format);
    }
}

/// The next command or field from `from` on: up to », or without one up to and with the
/// paragraph's end (MG2 lines). A value in quotation marks may hold both (setparas,
/// quotedend), and goes on to the story's end when the second mark is missing (openquote).
fn tag_from(story: &Story, from: Position) -> Option<Tag> {
    let paragraphs = &story.paragraphs;
    let start = (from.paragraph..paragraphs.len()).find_map(|p| {
        let skip = if p == from.paragraph { from.offset } else { 0 };
        Some(Position::new(p, skip + paragraphs[p].text()[skip..].find('«')?))
    })?;
    let first = start.offset + '«'.len_utf8();
    let mut text = paragraphs[start.paragraph].text()[first..].to_owned();
    let mut ends = tag_end(&text);
    for p in &paragraphs[start.paragraph + 1..] {
        if ends.is_some() {
            break;
        }
        text.push('\r');
        text.push_str(p.text());
        ends = tag_end(&text);
    }
    let at = ends.unwrap_or(text.len());
    let mark = text[at..].chars().next().map_or(0, char::len_utf8);
    let last = paragraphs.len() - 1;
    let end = if at == text.len() {
        Position::new(last, paragraphs[last].text().len())
    } else {
        after(start, &text[..at + mark], '«'.len_utf8())
    };
    text.truncate(at);
    Some(Tag { start, end, text })
}

/// Where a letter's first DATA command stands, and the name in it.
pub(crate) fn data_command(story: &Story) -> Option<(Position, Position, String)> {
    let mut at = Position::new(0, 0);
    while let Some(tag) = tag_from(story, at) {
        if let Command::Data(name) = Command::read(&tag.text) {
            return Some((tag.start, tag.end, name));
        }
        at = tag.end;
    }
    None
}

/// Where the text of a tag ends in `text`, which starts with it; `None` if that goes on in the
/// next paragraph, or does not come at all.
fn tag_end(text: &str) -> Option<usize> {
    let fields = may_hold_fields(text);
    let (mut quoted, mut value, mut inner) = (false, false, false);
    for (at, c) in text.char_indices() {
        match c {
            _ if quoted => quoted = !is_quote(c),
            '«' if at >= fields => inner = true,
            '»' if inner => inner = false,
            '»' | '\r' => return Some(at),
            '=' | '≠' | '<' | '>' | '≤' | '≥' => value = true,
            ' ' => {}
            _ => {
                quoted = value && is_quote(c);
                value = false;
            }
        }
    }
    None
}

/// From where on the text of a command may hold fields in « and » of their own: INCLUDE's
/// document and the question of ASK and SET.
fn may_hold_fields(text: &str) -> usize {
    let command = text.trim_start_matches(' ');
    let (word, rest) = command.split_once(' ').unwrap_or((command, ""));
    let question = || {
        let (_, value) = rest.split_once('=')?;
        value.trim_start_matches(' ').strip_prefix('?')
    };
    let held = match word.to_uppercase().as_str() {
        "INCLUDE" => Some(rest),
        "ASK" | "SET" => question(),
        _ => None,
    };
    held.map_or(usize::MAX, |held| text.len() - held.len())
}

/// The place behind the first `skip` bytes at `start` and then `text`.
fn after(start: Position, text: &str, skip: usize) -> Position {
    match text.rfind('\r') {
        None => Position::new(start.paragraph, start.offset + skip + text.len()),
        Some(at) => Position::new(start.paragraph + text.matches('\r').count(), text.len() - at - 1),
    }
}

/// Whether an IF holds: with numbers on both sides they are compared as such, else as texts,
/// which can only be equal or not; without a test, whether the field has a value.
fn compare(value: &str, test: Option<(Operator, String)>, decimal: Option<char>) -> (bool, Option<Problem>) {
    let Some((operator, other)) = test else { return (!value.is_empty(), None) };
    if let (Some(a), Some(b)) = (number(value, decimal), number(&other, decimal)) {
        return (a.partial_cmp(&b).is_some_and(|order| operator.holds(order)), None);
    }
    match operator {
        Operator::Equal => (value == other, None),
        Operator::NotEqual => (value != other, None),
        // Which goes on as if it were an equals sign (MG2 texts).
        _ => (value == other, Some(Problem::Operator)),
    }
}

impl Command {
    fn read(text: &str) -> Command {
        let text = text.trim_start_matches(' ');
        let end = text.find(' ').unwrap_or(text.len());
        let (word, rest) = text.split_at(end);
        let rest = rest.trim_start_matches(' ');
        match word.to_uppercase().as_str() {
            "IF" => {
                let Some(at) = rest.find(['=', '≠', '<', '>', '≤', '≥']) else {
                    return Command::If { field: rest.to_owned(), test: None };
                };
                let (operator, value) = Operator::read(&rest[at..]);
                Command::If { field: rest[..at].to_owned(), test: Some((operator, unquoted(value))) }
            }
            "ELSE" => Command::Else,
            "ENDIF" => Command::Endif,
            "SET" | "ASK" => {
                let (field, value) = rest.split_once('=').unwrap_or((rest, ""));
                let value = match value.trim_start_matches(' ').strip_prefix('?') {
                    Some(message) => Value::Asked(message.to_owned()),
                    None => Value::Is(unquoted(value)),
                };
                let field = field.to_owned();
                if word.eq_ignore_ascii_case("SET") {
                    Command::Set { field, value }
                } else {
                    Command::Ask { field, value }
                }
            }
            "DATA" => Command::Data(rest.to_owned()),
            "INCLUDE" => Command::Include(rest.to_owned()),
            "OMIT" => Command::Omit,
            "NEXT" => Command::Next,
            _ => Command::Field(text.to_owned()),
        }
    }
}

impl Operator {
    /// The operator `text` starts with, and what comes after it.
    fn read(text: &str) -> (Operator, &str) {
        use Operator::*;
        let signs = [
            ("<>", NotEqual),
            ("<=", LessOrEqual),
            (">=", GreaterOrEqual),
            ("=", Equal),
            ("≠", NotEqual),
            ("≤", LessOrEqual),
            ("≥", GreaterOrEqual),
            ("<", Less),
            (">", Greater),
        ];
        let read = signs.iter().find_map(|&(sign, operator)| Some((operator, text.strip_prefix(sign)?)));
        read.unwrap_or((Equal, text))
    }

    fn holds(self, order: std::cmp::Ordering) -> bool {
        match self {
            Operator::Equal => order.is_eq(),
            Operator::NotEqual => order.is_ne(),
            Operator::Less => order.is_lt(),
            Operator::LessOrEqual => order.is_le(),
            Operator::Greater => order.is_gt(),
            Operator::GreaterOrEqual => order.is_ge(),
        }
    }
}

/// A value without the spaces around it and the quotation marks it may stand in.
fn unquoted(value: &str) -> String {
    let value = value.trim_matches(' ');
    let inner = value.strip_prefix(is_quote).map(|v| v.strip_suffix(is_quote).unwrap_or(v));
    inner.unwrap_or(value).to_owned()
}

/// The number that `text` is, as WriteNow reads one. With today's habits, which give the decimal sign of the program's
/// language, also as people there write it: 12,50 and 1.250,00 in Dutch, and 1,250.00 in English.
fn number(text: &str, decimal: Option<char>) -> Option<f64> {
    let text = text.trim_matches(' ');
    if let Some(written) = decimal.and_then(|decimal| written_number(text, decimal)) {
        return Some(written);
    }
    let plain = text.chars().all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | 'e' | 'E'));
    text.parse().ok().filter(|_| plain)
}

/// A number with this decimal sign, or with the other one between its thousands.
fn written_number(text: &str, decimal: char) -> Option<f64> {
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    let (sign, text) = match text.strip_prefix('-') {
        Some(rest) => (-1.0, rest),
        None => (1.0, text),
    };
    let (whole, fraction) = text.split_once(decimal).unwrap_or((text, ""));
    let mut parts = whole.split(if decimal == ',' { '.' } else { ',' });
    let first = parts.next().filter(|first| digits(first))?;
    let mut joined = first.to_owned();
    for part in parts {
        if !(1..=3).contains(&first.len()) || part.len() != 3 || !digits(part) {
            return None;
        }
        joined.push_str(part);
    }
    if !digits(fraction) {
        return None;
    }
    format!("{joined}.{fraction}").parse().ok().map(|number: f64| sign * number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::{CharFormat, ParaFormat};
    use crate::layout::ScreenMetrics;
    use crate::session::Session;

    const CITIES: &str = "Name\tCity\tAge\rAnn\tParis\t30\rBob\tRome\t41\rCarla\tOslo\t52";

    fn text(text: &str) -> Document {
        Document::from_text(text, false)
    }

    /// Runs a merge to its end: the steps it stopped at, and the letters' texts with | between
    /// letters and / between paragraphs.
    fn run(letter: &str, data: &str, range: [Option<usize>; 2], answers: &[&str]) -> (Vec<Step>, String) {
        let mut merge = Merge::new(text(&format!("«DATA people»{letter}")), range[0], range[1]).unwrap();
        let mut answers = answers.iter();
        let mut steps = Vec::new();
        loop {
            let step = merge.step(&ScreenMetrics::default());
            match &step {
                Step::Done => break,
                Step::Document { name, data: true } => {
                    merge.provide(name, (name == "people").then(|| text(data)));
                    continue;
                }
                Step::Document { name, data: false } => {
                    merge.provide(name, (name == "more").then(|| text("some «Name»\rmore")));
                    continue;
                }
                Step::Ask { .. } => merge.answer(answers.next().unwrap_or(&"")),
                Step::Problem(_) => {}
            }
            steps.push(step);
        }
        let mut out = String::new();
        for p in &merge.finish().body.paragraphs {
            out.push_str(match p.break_before {
                Break::Page => "|",
                _ if out.is_empty() => "",
                _ => "/",
            });
            out.push_str(p.text());
        }
        (steps, out)
    }

    fn merged(letter: &str, data: &str) -> String {
        let (steps, out) = run(letter, data, [None, None], &[]);
        assert_eq!(steps, []);
        out
    }

    #[test]
    fn data_documents() {
        let read = |s: &str| Data::read(&text(s)).map(|d| (d.names, d.records));
        let strings = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(read(""), None);
        let (names, records) =
            read("Name, City\tAge\r\rAnn ,\t30\r\t\rBob\r\"a, \"\"b\"\"\rc\",“d”,e\"f,").unwrap();
        assert_eq!(names, strings(&["name", "city", "age"]));
        let want = [&["Ann", "", "30"][..], &["", ""], &["Bob"], &["a, \"b\"\rc", "d", "e\"f", ""]];
        assert_eq!(records, want.map(strings));
        // Excel's list where numbers have a comma.
        let (names, records) = read("Name;City\rAnn;\"Rome; Italy\"\rBob;1,5\t").unwrap();
        assert_eq!(names, strings(&["name", "city"]));
        assert_eq!(records, [strings(&["Ann", "Rome; Italy"]), strings(&["Bob", "1,5\t"])]);
        assert_eq!(read("Name;City,Age\rAnn").unwrap().0, strings(&["name;city", "age"]));
        // A document of another program starts with the markers of its header and footer.
        assert_eq!(read("\u{e001}\u{e002}Name\rAnn").unwrap().0, strings(&["name"]));
        // A note and a picture do not come along, and neither do their places in the text.
        let (names, records) = read("Name\u{e000}\rAnn\u{e000}\r\u{e003}Bob").unwrap();
        assert_eq!((names, records), (strings(&["name"]), vec![strings(&["Ann"]), strings(&["Bob"])]));
    }

    #[test]
    fn numbers_as_people_write_them() {
        let (dutch, english) = (Some(','), Some('.'));
        for (text, decimal, want) in [
            ("12,50", dutch, Some(12.5)),
            (" 1.250,00 ", dutch, Some(1250.0)),
            ("1.250", dutch, Some(1250.0)),
            ("-1.250.000,5", dutch, Some(-1_250_000.5)),
            ("12.50", dutch, Some(12.5)),
            (",5", dutch, Some(0.5)),
            ("1,250.00", english, Some(1250.0)),
            ("1,000", english, Some(1000.0)),
            ("4e2", english, Some(400.0)),
            ("+41", dutch, Some(41.0)),
            ("12,50", english, None),
            ("1.25,00", dutch, None),
            ("1250.000,5", dutch, None),
            ("1,2,3", dutch, None),
            ("€ 12,50", dutch, None),
            (",", dutch, None),
            ("-", dutch, None),
            ("", dutch, None),
            // WriteNow (MG2 odds).
            ("1,000", None, None),
            ("12,50", None, None),
            ("1.250", None, Some(1.25)),
        ] {
            assert_eq!(number(text, decimal), want, "{text} {decimal:?}");
        }
        let gifts = |habits| {
            let letter = text("«DATA people»«IF Amount > 50»much«ELSE»little«ENDIF»");
            let mut merge = Merge::new(letter, None, None).unwrap();
            (merge.habits, merge.language) = (habits, Language::find("nl", false));
            let (mut problems, metrics) = (0, ScreenMetrics::default());
            loop {
                match merge.step(&metrics) {
                    Step::Done => break,
                    Step::Document { name, .. } => {
                        merge.provide(&name, Some(text("Name;Amount\rAnn;12,50\rBob;1.250,00")))
                    }
                    Step::Problem(_) => problems += 1,
                    step => panic!("{step:?}"),
                }
            }
            let document = merge.finish();
            let letters: Vec<_> = document.body.paragraphs.iter().map(|p| p.text().to_owned()).collect();
            (problems, letters.concat())
        };
        assert_eq!(gifts(Habits::Today), (0, "littlemuch".to_owned()));
        assert_eq!(gifts(Habits::WriteNow).0, 2);
    }

    #[test]
    fn letters_for_records() {
        assert_eq!(
            merged("Dear «Name»,\rhow is « city »?", CITIES),
            "Dear Ann,/how is Paris?|Dear Bob,/how is Rome?|Dear Carla,/how is Oslo?"
        );
        let ranged = |from, to| run("«Name»", CITIES, [from, to], &[]).1;
        assert_eq!(ranged(Some(2), None), "Bob|Carla");
        assert_eq!(ranged(None, Some(2)), "Ann|Bob");
        assert_eq!(ranged(Some(3), Some(9)), "Carla");
        assert_eq!(merged("«Name» «NEXT»«Name»", CITIES), "Ann Bob|Carla ");
        assert_eq!(merged("«Name»«IF City = Rome»«OMIT»«ENDIF»", CITIES), "Ann|Carla");
        assert_eq!(merged("«Name»\r«IF City = Oslo»«OMIT»«ENDIF»", CITIES), "Ann/|Bob/|");
        assert_eq!(merged("«Name\rfrom «City», «Age", "Name,City,Age\rAnn,Paris,30"), "Annfrom Paris, 30");
        assert_eq!(merged("«Name»", "Name\r\"Ann\rBell\""), "Ann/Bell");
    }

    #[test]
    fn conditions() {
        assert_eq!(merged("«IF Age > 40»old«ELSE»young«ENDIF»", CITIES), "young|old|old");
        assert_eq!(merged("«IF Age>=41.0»«IF City<>\"Oslo\"»a«ELSE»b«ENDIF»«ELSE»c«ENDIF»", CITIES), "c|a|b");
        assert_eq!(
            merged("«Name»«IF City = Rome» is\rin «City»«ENDIF».", CITIES),
            "Ann.|Bob is/in Rome.|Carla."
        );
        assert_eq!(merged("«IF City»«City»«ELSE»?«ENDIF»", "Name,City\rAnn\rBob,Rome"), "?|Rome");
        // Texts can only be equal or not: another sign is an error, and works as an equals sign.
        let (steps, out) = run("«IF City > Oslo»x«ENDIF»«Age»", CITIES, [Some(2), None], &[]);
        assert_eq!((steps, out.as_str()), (vec![Step::Problem(Problem::Operator); 2], "41|x52"));
    }

    #[test]
    fn values_asked_for() {
        assert_eq!(merged("«SET a = \"1\r»\"»«a»", "Name\rAnn"), "1/»");
        assert_eq!(merged("«Name»«SET a = \"1»«a»\r«Name»", "Name\rAnn"), "Ann");
        assert_eq!(merged("«SET Word = \"Hello\"»«Word» «Name»", CITIES), "Hello Ann|Hello Bob|Hello Carla");
        assert_eq!(merged("«Name» «SET Name = Zed»«Name»", CITIES), "Ann Zed|Bob Zed|Carla Zed");
        let ask = |message: &str, before: &str| Step::Ask { message: message.into(), before: before.into() };
        let (steps, out) = run("«SET Word =?»«word»", CITIES, [None, None], &["Hi"]);
        assert_eq!((steps, out.as_str()), (vec![ask("What is the value of word?", "")], "Hi|Hi|Hi"));
        let problem = Step::Problem(Problem::NoField);
        let letter = "«ASK Word =?«Street»For «name»»«word»";
        let (steps, out) = run(letter, CITIES, [None, Some(2)], &["Hi", "Ho"]);
        let want = vec![problem.clone(), ask("For Ann", ""), problem, ask("For Bob", "Hi")];
        assert_eq!((steps, out.as_str()), (want, "Hi|Ho"));
        assert_eq!(merged("«INCLUDE «File»»!", "Name,File\rAnn,more"), "some Ann/more!");
        assert_eq!(merged("«INCLUDE more»-«INCLUDE more»", "Name\rAnn"), "some Ann/more-some Ann/more");
        assert_eq!(merged("«SET Word = «Name»»«Word»", "Name\rAnn"), "»«Name");
        let (steps, out) = run("«ASK Word =?Which word»«word»", CITIES, [None, Some(2)], &["Hi", "Ho"]);
        assert_eq!((steps, out.as_str()), (vec![ask("Which word", ""), ask("Which word", "Hi")], "Hi|Ho"));
    }

    /// A table's cells have their turn where it stands: a NEXT behind it comes too late for them
    /// (MG3 table, tablenext).
    #[test]
    fn tables() {
        let mut session = Session::open(text("«DATA people»\r«NEXT»«Name»"), ScreenMetrics::default());
        session.key("alt+Right").unwrap();
        session.insert_table_with(1, 2, 1);
        session.type_text("«Name»");
        session.key("Tab").unwrap();
        session.type_text("«City»");
        let mut merge = Merge::new(session.document(), None, None).unwrap();
        let metrics = ScreenMetrics::default();
        assert_eq!(merge.step(&metrics), Step::Document { name: "people".into(), data: true });
        merge.provide("people", Some(text(CITIES)));
        assert_eq!(merge.step(&metrics), Step::Done);
        let mut letters = Vec::new();
        for p in merge.finish().body.paragraphs {
            for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                letters.push(cell.story.text());
            }
            letters.push(p.text().to_owned());
        }
        letters.retain(|text| !text.is_empty());
        assert_eq!(letters, ["Ann", "Paris", "Bob", "Carla", "Oslo"]);
    }

    /// A sheet of labels ends with the last record, and does not have it again in every cell that is left.
    #[test]
    fn labels() {
        let mut session = Session::open(text("«DATA people»\r"), ScreenMetrics::default());
        session.key("alt+Down").unwrap();
        session.insert_table_with(1, 3, 1);
        session.type_text("«Name»«NEXT»");
        session.key("Tab").unwrap();
        session.type_text("«Name»«NEXT»");
        session.key("Tab").unwrap();
        session.type_text("«Name»");
        let cells = |last: usize| {
            let mut merge = Merge::new(session.document(), None, Some(last)).unwrap();
            let metrics = ScreenMetrics::default();
            while let Step::Document { name, .. } = merge.step(&metrics) {
                merge.provide(&name, Some(text("Name\rAnn\rBob\rCas\rDee\rEve")));
            }
            let paragraphs = merge.finish().body.paragraphs;
            let tables = paragraphs.iter().filter_map(|p| p.table_before.as_ref());
            tables
                .map(|t| t.cells.iter().map(|c| c.story.text()).collect::<Vec<_>>().join("|"))
                .collect::<Vec<_>>()
        };
        assert_eq!(cells(6), ["Ann|Bob|Cas", "Dee|Eve|"]);
        assert_eq!(cells(4), ["Ann|Bob|Cas", "Dee||"]);
        assert_eq!(cells(3), ["Ann|Bob|Cas"]);
    }

    /// What is wrong stands in the letter, inside the tag; the merge goes on behind it.
    #[test]
    fn problems() {
        let one = "Name\rAnn";
        let wrong = |letter: &str, problem: Problem| {
            let (steps, out) = run(letter, one, [None, None], &[]);
            assert_eq!(steps, [Step::Problem(problem)]);
            assert_eq!(out.matches(&note(problem, Language::default())).count(), 1);
            out.replace(&note(problem, Language::default()), "#")
        };
        assert_eq!(wrong("«Nane» «Name»", Problem::NoField), "«Nane#» Ann");
        assert_eq!(wrong("«ELSE»«Name»", Problem::StrayElse), "«ELSE#»Ann");
        assert_eq!(wrong("«Name»«ENDIF».", Problem::StrayEndif), "Ann«ENDIF#».");
        assert_eq!(wrong("«IF Name = Bob»x«Name»", Problem::OpenIf), "xAnn#");
        assert_eq!(wrong("«INCLUDE less»«Name»", Problem::NoDocument), "«INCLUDE less#»Ann");
        // A document that includes itself.
        let mut merge = Merge::new(text("«INCLUDE self»"), None, None).unwrap();
        let metrics = ScreenMetrics::default();
        assert_eq!(merge.step(&metrics), Step::Document { name: "self".into(), data: false });
        merge.provide("self", Some(text("a«INCLUDE self»")));
        assert_eq!(merge.step(&metrics), Step::Problem(Problem::NoDocument));
        assert_eq!(merge.step(&metrics), Step::Done);
        assert!(merge.finish().body.text().starts_with(&"a".repeat(INCLUDES)));
        assert!(Merge::new(text("«Name»"), Some(4), Some(2)).is_none());
        // Stopped at a problem, the letter keeps the commands behind it.
        let mut merge = Merge::new(text("«Name»«IF City»."), None, None).unwrap();
        assert_eq!(merge.step(&ScreenMetrics::default()), Step::Problem(Problem::NoField));
        assert_eq!(
            merge.finish().body.text(),
            format!("«Name{}»«IF City».", note(Problem::NoField, Language::default()))
        );
        // Stopped at a question, it is an empty page.
        let mut merge = Merge::new(text("Dear «ASK Word =?»you."), None, None).unwrap();
        let ask = Step::Ask { message: "What is the value of word?".into(), before: String::new() };
        assert_eq!(merge.step(&ScreenMetrics::default()), ask);
        assert_eq!(merge.finish().body.text(), "");
        let mut merge = Merge::new(text("«DATA people»«Name»"), None, None).unwrap();
        let step = merge.step(&ScreenMetrics::default());
        assert_eq!(step, Step::Document { name: "people".into(), data: true });
        merge.provide("people", Some(text("Name")));
        assert_eq!(merge.step(&ScreenMetrics::default()), Step::Problem(Problem::NoData));
        assert_eq!(merge.step(&ScreenMetrics::default()), Step::Done);
        assert_eq!(
            merge.finish().body.text(),
            format!("«DATA people{}»", note(Problem::NoData, Language::default()))
        );
    }

    /// A header from the second page on is on that of its own letter only, and not on the first of the next one. In
    /// WriteNow's habits it goes on as it does in any document.
    #[test]
    fn headers_of_letters() {
        let metrics = ScreenMetrics::default();
        let mut session = Session::open(text("«DATA people»Dear «Name»,\r"), &metrics);
        session.key("alt+Down").unwrap();
        session.insert_break(Break::Page);
        session.insert_header_footer(false);
        session.type_text("To «Name»");
        let on_pages = |habits: Habits, pages: Pages| {
            let mut letter = session.document();
            letter.pages_mut(false)[1] = pages;
            let mut merge = Merge::new(letter, None, Some(2)).unwrap();
            merge.habits = habits;
            assert_eq!(merge.step(&metrics), Step::Document { name: "people".into(), data: true });
            merge.provide("people", Some(text(CITIES)));
            assert_eq!(merge.step(&metrics), Step::Done);
            let doc = merge.finish();
            let header = |page: &crate::print::PrintedPage| -> String {
                let lines = page.lines.iter().filter(|line| matches!(line.part, Part::Header(_)));
                lines
                    .map(|line| &line.story(&doc).paragraphs[line.paragraph].text()[line.range.clone()])
                    .collect()
            };
            crate::print::print(&doc, &metrics).iter().map(header).collect::<Vec<_>>()
        };
        assert_eq!(on_pages(Habits::Today, Pages::Both), ["", "To Ann", "", "To Bob"]);
        assert_eq!(on_pages(Habits::WriteNow, Pages::Both), ["", "To Ann", "To Ann", "To Bob"]);
        assert_eq!(on_pages(Habits::Today, Pages::Even), ["", "To Ann", "", "To Bob"]);
    }

    /// A header takes in what a document has, and says so if that is a header too.
    #[test]
    fn include_in_a_header() {
        let mut session = Session::open(text("Dear Ann"), ScreenMetrics::default());
        session.insert_header_footer(false);
        session.type_text("«INCLUDE more»");
        let letter = session.document();
        let include = |more: Document| {
            let mut merge = Merge::new(letter.clone(), None, None).unwrap();
            let first = merge.step(&ScreenMetrics::default());
            assert_eq!(first, Step::Document { name: "more".into(), data: false });
            merge.provide("more", Some(more));
            let step = merge.step(&ScreenMetrics::default());
            while merge.step(&ScreenMetrics::default()) != Step::Done {}
            (step, merge.finish().headers[1].text().trim_start().to_owned())
        };
        assert_eq!(include(text("Bell & Son")), (Step::Done, "Bell & Son".to_owned()));
        let (step, header) = include(letter.clone());
        assert_eq!(step, Step::Problem(Problem::OnlyInText));
        assert_eq!(header, format!("«INCLUDE more{}»", note(Problem::OnlyInText, Language::default())));
    }

    /// Merges documents WriteThen made for the experiments MG1 to MG3 and MG6 and compares the result with
    /// the document WriteNow saved.
    #[test]
    fn lab_merge() {
        let Ok(lab) = std::env::var("WRITETHEN_LAB") else { return };
        let lab = std::path::Path::new(&lab);
        let Ok(metrics) = std::fs::read_to_string(lab.join("metrics.txt")) else { return };
        let metrics = ScreenMetrics::parse(&metrics);
        let only = std::env::var("MERGE_ONLY").ok();
        let (mut failures, mut seen) = (Vec::new(), 0);
        for set in ["MG1", "MG2", "MG3", "MG6"] {
            let Ok(dir) = std::fs::read_dir(lab.join("docs").join(set)) else { continue };
            let mut paths: Vec<_> = dir.flatten().map(|e| e.path()).collect();
            paths.sort();
            for path in paths {
                let file = path.file_name().unwrap().to_string_lossy().into_owned();
                let Some(name) = file.strip_suffix(".letter.wn") else { continue };
                // Tables were made in WriteNow.
                if name.starts_with("table") || only.as_ref().is_some_and(|only| only != name) {
                    continue;
                }
                let read = |end: &str| {
                    let data = std::fs::read(path.with_file_name(format!("{name}{end}"))).ok()?;
                    let text = || Document::from_text(&crate::mac_roman::decode(&data), false);
                    Some(crate::wn::read(&data).unwrap_or_else(|_| text()))
                };
                let Some(want) = read(".wn") else { continue };
                let range = match name {
                    "rmiddle" => [Some(2), Some(4)],
                    "rfrom" => [Some(3), None],
                    "rto" | "rletters" => [None, Some(2)],
                    "rzero" => [Some(0), Some(2)],
                    "rbeyond" => [Some(4), Some(9)],
                    "rafter" => [Some(7), Some(9)],
                    "rturned" => [Some(4), Some(2)],
                    "romit" => [Some(1), Some(3)],
                    "rnext" => [Some(2), Some(3)],
                    _ => [None, None],
                };
                let mut answers = match name {
                    "ask" => ["One", "Two", "Three"].iter(),
                    "asknested" => [""].iter(),
                    "askname" | "askcancel" | "askstop" => ["One"].iter(),
                    "settext" => ["Hi"].iter(),
                    _ => ["Hi all"].iter(),
                };
                // The others were changed in WriteNow before the merge.
                if name.ends_with("saved") || set == "MG6" && !["notedata", "notename"].contains(&name) {
                    continue;
                }
                let mut merge = Merge::new(read(".letter.wn").unwrap(), range[0], range[1]).unwrap();
                loop {
                    match merge.step(&metrics) {
                        Step::Done => break,
                        Step::Document { name, .. } => {
                            let document = read(&format!(".{name}.wn"));
                            merge.provide(&name, document);
                        }
                        Step::Ask { .. }
                            if ["askcancel", "askstop"].contains(&name) && answers.len() == 0 =>
                        {
                            break;
                        }
                        // Later questions got only Return: the answer before.
                        Step::Ask { before, .. } => merge.answer(answers.next().unwrap_or(&before.as_str())),
                        Step::Problem(_) if name.starts_with("stop") => break,
                        Step::Problem(_) => {}
                    }
                }
                seen += 1;
                let (want, got) = (describe(&want), describe(&merge.finish()));
                if want != got {
                    let differ = want.iter().zip(&got).find(|(w, g)| w != g);
                    failures.push(format!(
                        "{set} {name}: {} and {} lines, first {differ:#?}",
                        want.len(),
                        got.len()
                    ));
                }
            }
        }
        eprintln!("merged {seen} letters");
        assert!(failures.is_empty(), "{} of {seen} differ:\n{}", failures.len(), failures.join("\n"));
    }

    fn describe(doc: &Document) -> Vec<String> {
        fn add(name: &str, story: &Story, out: &mut Vec<String>) {
            for p in &story.paragraphs {
                for cell in p.table_before.iter().flat_map(|t| &t.cells) {
                    add(name, &cell.story, out);
                }
                let mut at = 0;
                let runs = p.runs().iter().map(|r| {
                    at += r.len;
                    let format = if r.format == CharFormat::default() {
                        String::new()
                    } else {
                        format!(" {:?}", r.format)
                    };
                    format!("{:?}{format}", &p.text()[at - r.len..at])
                });
                let runs: Vec<_> = runs.collect();
                let format =
                    if p.format == ParaFormat::default() { String::new() } else { format!("{:?}", p.format) };
                out.push(format!("{name}: {:?} {} {format} {}", p.break_before, p.keep, runs.join(", ")));
            }
        }
        let mut out = vec![format!("{:?}", doc.paper)];
        add("body", &doc.body, &mut out);
        doc.headers.iter().skip(1).for_each(|s| add("header", s, &mut out));
        doc.footers.iter().skip(1).for_each(|s| add("footer", s, &mut out));
        doc.footnotes.iter().for_each(|s| add("note", s, &mut out));
        out
    }
}
