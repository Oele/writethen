# Find/Replace

Observed in WriteNow 4.0.2 with Edit ▸ Find/Replace… (⌘F), the window described in [dialogs.md](dialogs.md). Experiment S1 (each variant run once, in two runs of WriteNow) types "catalog Cat cat CAT cat." in a new document, places the insertion point or a selection, sets the window's fields and check boxes, clicks its buttons, goes back to the document by clicking its title bar and types "@", which replaces what is selected or shows where the insertion point is. Each variant's actions are logged; the core's `session` tests replay all 18 logs and get WriteNow's text.

Experiment S2 (each variant once) went on with what is searched, whole words, accents and Replace All, S3 (66 variants, each once from a fresh boot) with several headers and notes, tables, going round, quotation marks, returns and tabs. The core replays both too, but for what [deviations.md](../docs/deviations.md) lists.

The window's fields and check boxes keep their state from one use to the next, also after the document is closed and another made. Clicking a background document's title bar brings it to the front without changing its selection. With the window in front ⌘F is Find Next (S3 findnext).

## Find

| Variant | Start | Find text, options | Found |
|---|---|---|---|
| start | insertion point at the start | "cat" | `catalog` (0): case does not matter, a match may be part of a word |
| twice | the same, Find twice | "cat" | `Cat` (8): the second Find goes on after the first match |
| word | start | "cat", Whole Word | `Cat` (8) |
| case | start | "Cat", Match Case | `Cat` (8) |
| caseword | start | "cat", Match Case, Whole Word | `cat` (12) |
| back | insertion point at the end | "cat", Find Backward | the last `cat` (20) |
| backcase | end | "CAT", Find Backward, Match Case | `CAT` (16) |
| end | end | "cat" | nothing: an alert "Text not found." with OK; the insertion point stays where it was |
| wrap | end | "cat", Wrap Around | `catalog` (0) |
| atmatch | insertion point just before `Cat` (8) | "cat" | `Cat` (8): a match that starts at the insertion point counts |
| sel | `catalog` selected | "cat" | `Cat` (8): not the match at the start of the selection |
| none | start | "xyz" | nothing: "Text not found."; the insertion point stays |

Find selects the match. It searches forward from the end of the selection ("aa" in `aaaaa b` found 0 and then 2: S2 overlap) and backward for the last match that starts before the selection's start. With an empty Find text it says "Text not found." (S2 emptyfind).

**Find Again** (⌘G) does what the Find button does, with the fields and check boxes as they are, Find Backward included, from the document's window or from the Find/Replace window (S2 again, againback, againend, againopen). With nothing looked for yet it opens the Find/Replace window (S2 unused).

Wrap Around goes on at the other end, over all that is searched, and finds the match that is selected again when it is the only one (S3 wrapself, backwrap, heads, notewrap, cellwrap). With several cells chosen Find goes on from the first of them (chosen). With several notes or headers selected it says "Text not found." and leaves them selected, and Replace says "You cannot delete or replace a selection that spans more than one header, footer, or footnote." (pieces, piecesrep). A match out of sight comes a quarter of the window down, as any place does ([screen.md](screen.md); far).

## What is searched (S2 and S3, each variant once)

- From the main text or a table's cell: the main text and its tables' cells, in reading order (cellbody: the text above a table, then its first cell). Not the footnotes (docnote).
- From a footnote: all the footnotes, the second after the first (notes); not the main text.
- From a header or footer: all the headers and footers, in the order Header/Footer View shows them, which is that of their markers (header; S3 heads, headsback).
- Never what another view shows, also with Wrap Around (S3 bodywrap, notewrap). A table in a header or a note is searched with the text round it, after what stands above it (notecell, headcell); from the text below a table, backward, its cells come from the last to the first (cellback).

## What matches

- Without Match Case, letters that differ in case or accent are the same: "é" and "e" each found é, É, e and E (accent, accente). "o" found ö, o and ø, "c" ç and c, "n" ñ and n, "a" å and a but not æ (accento, accentc, accentn, accenta). WriteThen does the same with the letters that Mac OS Roman lacks: "lodz" finds Łódź. With Match Case "e" found only e (accentcase).
- Typing makes curly quotation marks in the text, but not in the window's fields. Without Match Case "don't" with the straight mark finds don’t, and "\"cat\"" finds “cat” and «cat», and one curly mark the other; with Match Case they do not. The marks on the line, „ and ‚, are only found by themselves (S3 apos, aposcurly, quotes, guillemets, curlyfor, aposcase, quotescase, lowquotes). What is put in from the field keeps its straight mark (aposin).
- ß is not ss, œ not oe and ﬁ not fi (sharps, sharpfind, liga, ligafi).
- A space finds a hard space too, without Match Case (hard, hardcase).
- A soft hyphen, a note's reference and a header's or footer's marker are passed over, with Match Case too: "mistake" finds mis-take with a soft hyphen in it, and "house was" the words with a reference between them (soft, softcase, notefind, notein, notecase, headin). One behind the match is no part of it (softbehind, notebehind).
- A page number in the text is not found by its number (pagein), and is not passed over: "cattail" does not find "cat" and "tail" with one between them (numberin).
- Whole Word: letters and digits before or after the match go on the word, and so does an apostrophe between it and another letter (`cat's`, `x'cat`); hyphens, underscores, slashes, commas and quotation marks end it: Replace All made `cat's cat-tail cat_x cat9 9cat cat. (cat) cat,cat cat/cat` into `cat's dog-tail dog_x cat9 9cat dog. (dog) dog,dog dog/dog` (words), and `'cat' x'cat cat' cat's` into `'dog' x'cat dog' cat's` (quotes).

## Returns and tabs

What a field cannot hold it shows as a sign: pasted into it, a tab becomes `^T`, a return, a column break and a page break `^R` and a `^` `^^`, and a hard space a space; soft hyphens, page numbers and references go (S3 signs, signs2, tabfind, retfind). The signs can be typed as well, also with a small letter (caret, caretlow), in both fields: "," replaced with `^T` or `^R` puts tabs or returns there (caretput, caretputr). A `^` before anything else stands for itself (caretsign, caretx, caretput2; `^P` is nothing special, caretp, caretputp).

`^R` finds the end of a paragraph, and replacing it joins the two (caretr, retfind); also with Whole Word, where the next paragraph's first letter does not go on the word (caretword), and backward (caretback). The last paragraph of a document has none (caretlast). A column break and a page break are found as one too, and go (signs2, retbreak). WriteNow also finds the end of the paragraph before a table and of each cell, and as those cannot go, Replace All put its text into every cell: "16 occurrences were replaced." for a table of 15 cells (retcell).

## Replace

With "cat" to find and "dog" to replace it with, starting at the start of the text:

| Variant | Buttons | Result |
|---|---|---|
| one | Find, then Replace | `dogalog …` with the new `dog` selected |
| thenfind | Find, then Replace, then Find | `dogalog …` with the next match, `Cat` (8), selected |
| nosel | Replace, with nothing found or selected | nothing changes; no alert |
| all | Replace All | `dogalog dog dog dog dog.`: all five matches, without keeping their case; an alert "5 occurrences were replaced."; the insertion point after the last replacement |
| allword | Replace All, Whole Word | `catalog dog dog dog dog.`; "4 occurrences were replaced." |
| allcase | Replace All, Match Case | `dogalog Cat dog CAT dog.`, three replaced |

S2 (each variant once) adds:

- Replace replaces the selection whether or not it matches the Find text: with "log" selected and "cat" to find, `catalog` became `catadog` (mismatch).
- Replace All replaces every match in all that Find would go through, from its start: with the insertion point in the middle (middle), with some of the matches selected (selected) and with Find Backward on (allback). It counts them together (cellbody: one above the table and one in a cell, "2 occurrences were replaced."). One match gives "1 occurrences were replaced." (single), none "Text not found." (nothing). With an empty Replace with field the matches go (empty).
- The new text takes the format of the match's first character: of "cat" with only its c bold, all of the new word was bold (bold; S3 boldone with Replace), and with only its t bold none of it (boldlast).
- A note's reference in the match goes with it, and the note, without a question (S3 notefind, notein, headin). WriteThen keeps them.
- Both are called Replace in the Edit menu; Undo takes all of a Replace All back at once and brings the old selection back, and then it is Redo Replace (undo). It does so in notes and tables, and takes back a Replace, then Find with the match selected again (S3 notesundo, cellundo, boldundo, thenundo).

The core's `lab_replay_find` and `lab_replay_find_everywhere` tests replay the experiments and compare the texts with WriteNow's.

## Experiments

- S1: [experiments/S1-find.sh](../experiments/S1-find.sh)
- S2: [experiments/S2-find-more.sh](../experiments/S2-find-more.sh)
- S3: [experiments/S3-find-everywhere.sh](../experiments/S3-find-everywhere.sh)
