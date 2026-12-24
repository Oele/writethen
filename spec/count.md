# Counting words

Edit ▸ Count… shows a dialog with only OK: words, characters, paragraphs, characters per word and words per paragraph. With text selected the item is Count Selection…, and the dialog says "Counting words in selected text…" instead of "… in entire document…".

Observed in WriteNow 4.0.2 on System 7.5.5. Experiment N1 typed 28 short texts, each once in the same document after a fresh boot, and photographed the dialog. `core/src/count.rs` gives the same five values for each; its tests hold the texts and the numbers.

- A word is a run of letters and digits. An apostrophe in a word belongs to it ("don't stop": 2 words of 4.5 characters), and so do a full stop and a comma between digits ("3.14 and 1,000": 3 words of 4). Everything else parts words: a hyphen ("well-known fact": 3 words, though a double click takes "well-known" as one), a dash, a slash, an ampersand, a comma or full stop between letters ("one,two.three": 3), a tab and a hard space. Marks alone are no word.
- Characters: everything typed, spaces, tabs and marks included, and one for each Return or page break. For the whole document there is one more, for the end of its last paragraph, also when it is empty. Soft hyphens and footnote references do not count (soft, note).
- A tab with a leader is passed over, in words and in characters: "one" and "two" with a dotted tab between them are one word of 6 characters (LD1 count, once).
- Paragraphs: those that are not empty; one of three spaces counts (blanks, lastblank, onlyspace).
- Characters per word counts the characters inside words only. The averages have at most two decimals, rounded (3.67), and no trailing zeros (4.5, 3); without words, or without paragraphs, "n/a".
- A selection counts what is in it: "three" of "one two three" is 1 word, 5 characters and 0 paragraphs, words per paragraph "n/a" (select, part, middle). A selected paragraph mark is a character, and counts its paragraph only when text before it is selected too: from the end of "one" to the end of "two" gives 4 characters and 0 paragraphs (twoparas).
- Footnotes are left out (note). The paragraphs in a table's cells count like others, each with its end (table: "one two", two cells "in cell" and "three", and the empty line after the table: 5 words, 23 characters, 3 paragraphs).

## Open questions

- Headers, footers, and a selection of several cells. (The core leaves headers and footers out.)
- An apostrophe at the start or the end of a word ("'tis", "dogs'").

## Experiments

- N1: [experiments/N1-count.sh](../experiments/N1-count.sh)
- LD1: [experiments/LD1-leader-keys.sh](../experiments/LD1-leader-keys.sh)
