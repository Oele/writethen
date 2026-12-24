# Counting words

Edit ▸ Count… shows a dialog with only OK: words, characters, paragraphs, characters per word and words per paragraph. With text selected the item is Count Selection… and the dialog says "Counting words in selected text…". Otherwise it counts what the view shows: "Counting words in entire document…" for the main text alone, without headers, footers and notes (N2 head, foot, note); "… in headers and footers…" for all of those in Header/Footer View, and "… in footnotes…" for all notes in Footnote View (headview, noteview).

Observed in WriteNow 4.0.2 on System 7.5.5. Experiment N1 typed 28 short texts, each once in the same document after a fresh boot, and photographed the dialog; N2 did the same with 31 more, each once from a fresh boot. `core/src/count.rs` gives the same five values for each but the two that are named below; its tests hold the texts and the numbers.

- A word is a run of letters and digits. An apostrophe in a word belongs to it ("don't stop": 2 words of 4.5 characters), and so do a full stop and a comma between digits ("3.14 and 1,000": 3 words of 4). Everything else parts words: a hyphen ("well-known fact": 3 words, though a double click takes "well-known" as one), a dash, a slash, an ampersand, a comma or full stop between letters ("one,two.three": 3), a tab and a hard space. Marks alone are no word. An apostrophe at a word's start or end is none of its characters: "'tis so" is 2 words of 2.5, "dogs' tails" 2 of 4.5, "rock 'n' roll" 3 of 3 (N2 tis, dogs, rock).
- A page number, whatever its digits, a date or a time that is updated and the number before a note are one letter each: "one", a page number and "two" typed without spaces are one word of 7 characters, also on page 10 (page, page10), "one", a date as a marker and "two" three words of 2.33 (marker), and a note with "three" one word of 6 (noteview). A date as fixed text counts as what it says (date).
- é and ß are letters; Ê, µ, π and ™ part words, as they do for a double click (signs, from the sum of all; [deviations.md](../docs/deviations.md)).
- Characters: everything typed, spaces, tabs and marks included, and one for each Return, page break or column break (N2 column). A horizontal line counts for its paragraph's end only (line). For the whole document there is one more, for the end of its last paragraph, also when it is empty. Soft hyphens and footnote references do not count (soft, note).
- A tab with a leader is passed over, in words and in characters: "one" and "two" with a dotted tab between them are one word of 6 characters (LD1 count, once).
- Paragraphs: those that are not empty; one of three spaces counts (blanks, lastblank, onlyspace).
- Characters per word counts the characters inside words only. The averages have at most two decimals, rounded (3.67), and no trailing zeros (4.5, 3); without words, or without paragraphs, "n/a".
- A selection counts what is in it: "three" of "one two three" is 1 word, 5 characters and 0 paragraphs, words per paragraph "n/a" (select, part, middle). A selected paragraph mark is a character, and counts its paragraph only when text before it is selected too: from the end of "one" to the end of "two" gives 4 characters and 0 paragraphs (twoparas; with ⇧⌘↓ the same, N2 shifted). Three clicks take the mark along: "one" is 4 characters and 1 paragraph then (triple), and so is a cell's text selected with Tab (tabcell). ⌘A does not take the last paragraph's: "one two" is 7 characters and 0 paragraphs, in a header too (allone, allhead).
- ⌘A in the notes counts the last one's paragraph, though not its end as a character: "three four" in a note is 1 paragraph of 11 characters, two notes are 2 paragraphs (allnote, notesall), where ⇧⌘↑ over the same note gives 0 (notekeys).
- Several chosen cells count each with its end: eight cells of which two hold "one" and "two" are 2 words, 14 characters and 2 paragraphs (cells).
- Footnotes are left out (note). The paragraphs in a table's cells count like others, each with its end (table: "one two", two cells "in cell" and "three", and the empty line after the table: 5 words, 23 characters, 3 paragraphs).

## Experiments

- N1: [experiments/N1-count.sh](../experiments/N1-count.sh)
- N2: [experiments/N2-count-elsewhere.sh](../experiments/N2-count-elsewhere.sh)
- LD1: [experiments/LD1-leader-keys.sh](../experiments/LD1-leader-keys.sh)
