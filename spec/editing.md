# Editing

What typing and deleting do to formats and rulers. Experiment E1 builds small documents with the keyboard and saves them as WriteNow documents and as RTF. It was run twice: the second time with the join and split variants corrected (see "Leaving the ruler") and three variants added; the variants both runs share gave the same documents. The core's `session` tests replay E1's logged actions and compare text, alignment and character formats with the documents WriteNow saved (all 11 agree).

## The format typed text gets

| Variant | What was done | Result |
|---|---|---|
| afterbold | "Alpha **bravo** charlie.", "X" typed right after "bravo" | "**bravoX**": the X is bold |
| beforebold | the same, "Y" typed right before "bravo" | "Alpha Y**bravo**": the Y is plain |
| firstbold | "**bravo** charlie.", "W" typed at the very start of the paragraph | "**Wbravo**": the W is bold |
| replace | "bravo" selected (Shift-Option-Left from its end) and replaced by "Z" | "Alpha **Z** charlie.": the Z is bold |
| emptied | "Alpha **bravo**" all selected, deleted, then "Z" typed | "Z" plain |
| mixed | " **bravo**" (a plain space, then bold) selected and replaced by "Z" | "AlphaZ charlie.": the Z is plain |

Typed text takes the format of the character before the insertion point, or at the start of a paragraph the format of its first character. Text typed over a selection takes the format of the first selected character; so does text typed after everything was deleted.

## Paragraphs

- Return in the middle of a centred paragraph gives two centred paragraphs (split, both runs).
- Joining a centred "Alpha bravo." and a right-aligned "Charlie delta." by deleting the mark between them, with Delete at the start of the second or forward delete at the end of the first, gives one centred paragraph: the first paragraph's ruler stays (joinback, joinfwd, second run).
- When the first paragraph is empty, its mark deleted the same two ways, the second paragraph's ruler stays (the first run, whose insertion point was not where the experiment meant it to be).

## Leaving the ruler

With the ruler active (spec/ruler.md), a click in the text makes the ruler inactive and does nothing else: the insertion point is then at the start of the paragraph the ruler applied to, not where the click was. A second click puts it where it was clicked. In the first run, three variants (joinback, joinfwd, split) relied on one click, and text typed next went to the start of the paragraph; in the second, ruler1 (one click, then "#") gives "#Alpha bravo." and ruler2 (two clicks) "Alpha bravo.#".

## Undo

Experiment E2 (each variant run once) makes a small edit, photographs the Edit menu, presses ⌘Z, saves the text, then types "#" to show where the insertion point or selection was, and saves again. The core replays all 12 logs and gets WriteNow's text.

Undo has one level. Its menu item names the last step ("Undo Typing", "Undo Style Change", "Undo Cut", "Undo Paste"); after ⌘Z it reads "Redo …", and ⌘Z again puts the step back.

| Variant | Before ⌘Z | After ⌘Z | "#" typed then |
|---|---|---|---|
| typing | "Alpha bravo." typed | empty | `#` |
| typing2 | "Alpha", ←, "X" | `Alpha` | `Alph#a`: only the X was undone |
| redo | "Alpha", ⌘Z | `Alpha` (redone) | `Alpha#` |
| back | "Alpha bravo", Delete ×3 | empty | `#` |
| typeback | "Alpha bravo", Delete ×3, "XY" | empty | `#` |
| return | "Alpha", Return, "bravo" | empty | `#` |
| click | "Alpha bravo", a click at the line's start | empty | `#` |
| twice | "Alpha", a click at its start, "X", ⌘Z | `XAlpha` (redone) | `X#Alpha` |
| bold | "Alpha bravo.", Select All, ⌘B | `Alpha bravo.`, plain (RTF) | `#`: all was selected |
| cut | "bravo" double-clicked and cut | `Alpha bravo charlie.` | `Alpha # charlie.`: "bravo" selected |
| replace | "bravo" double-clicked, "Z" typed | `Alpha bravo charlie.` | `Alpha # charlie.`: "bravo" selected |
| paste | "Alpha" copied, pasted at the end | `Alpha bravo.` | `Alpha bravo.#` |

- Typed characters, Return, Delete and forward delete make one Typing step, until the insertion point is moved (by a key or a click) or another command runs; the next character typed then starts a new step. Moving the insertion point does not take the step away: ⌘Z after a click still undoes the typing before it.
- Undo puts back the text and the selection as they were before the step: the insertion point where the typing started, the cut or replaced text selected, the selection a Style command applied to. Redo puts back the text and selection as they were after it: the insertion point after the typing.

## Open questions

- Which ruler stays when a selection from the start of a filled paragraph into the next one is deleted (the core keeps the last paragraph's, as for an empty first paragraph).
- Formats of pasted text, and of text typed after a Style command at an insertion point that then moves.
- Which other commands are steps (ruler changes, Font and Size, Clear, Find/Replace), whether Copy or a Style command at an insertion point ends a Typing step, and what Undo says after Select All.
