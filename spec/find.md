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

Find selects the match. The core searches forward from the end of the selection and backward for the last match that starts before the selection's start; S1 does not show whether a forward search starts at the selection's end or one character after its start, nor what Whole Word counts as a word character beyond letters.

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

## Open questions

- Whether Replace checks that the selection matches the Find text; what Replace All says when nothing matches, and whether it starts at the start of the text or at the insertion point.
- Whether Find goes across paragraph marks and what it does with formatting; what Undo calls Replace and Replace All.
- Case folding of letters outside ASCII (é and É).
