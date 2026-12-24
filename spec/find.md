# Find/Replace

Observed in WriteNow 4.0.2 with Edit ▸ Find/Replace… (⌘F), the window described in [dialogs.md](dialogs.md). Experiment S1 (each variant run once, in two runs of WriteNow) types "catalog Cat cat CAT cat." in a new document, places the insertion point or a selection, sets the window's fields and check boxes, clicks its buttons, goes back to the document by clicking its title bar and types "@", which replaces what is selected or shows where the insertion point is. Each variant's actions are logged; the core's `session` tests replay all 18 logs and get WriteNow's text.

The window's fields and check boxes keep their state from one use to the next, also after the document is closed and another made. Clicking a background document's title bar brings it to the front without changing its selection.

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

## What is searched (S2, each variant once)

- From the main text or a table's cell: the main text and its tables' cells, in reading order (cellbody: the text above a table, then its first cell). Not the footnotes (docnote).
- From a footnote: all the footnotes, the second after the first (notes); not the main text.
- From a header: the header (header; with several headers and footers, the core goes through all in the order Header/Footer View shows them, by analogy).

## What matches

- Without Match Case, letters that differ in case or accent are the same: "é" and "e" each found é, É, e and E (accent, accente). "o" found ö, o and ø, "c" ç and c, "n" ñ and n, "a" å and a but not æ (accento, accentc, accentn, accenta). WriteThen does the same with the letters that Mac OS Roman lacks: "lodz" finds Łódź. With Match Case "e" found only e (accentcase).
- Whole Word: letters and digits before or after the match go on the word, and so does an apostrophe between it and another letter (`cat's`, `x'cat`); hyphens, underscores, slashes, commas and quotation marks end it: Replace All made `cat's cat-tail cat_x cat9 9cat cat. (cat) cat,cat cat/cat` into `cat's dog-tail dog_x cat9 9cat dog. (dog) dog,dog dog/dog` (words), and `'cat' x'cat cat' cat's` into `'dog' x'cat dog' cat's` (quotes).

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
- The new text takes the format of the match's first character: of "cat" with only its c bold, all of the new word was bold (bold).
- Both are called Replace in the Edit menu; Undo takes all of a Replace All back at once and brings the old selection back, and then it is Redo Replace (undo).

The core's `lab_replay_find` test replays both experiments and compares the texts with WriteNow's.

## Open questions

- Whether ß matches ss without Match Case.
- Find with several headers and footers. A Find text with a paragraph mark or a tab, if one can be pasted.
