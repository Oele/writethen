# Keyboard: moving the insertion point and selecting

Observed in WriteNow 4.0.2 on System 7.5.5 with an extended keyboard, untitled document, Geneva 12. Experiment K1 types three short paragraphs,

    Alpha bravo charlie.
    Delta echo foxtrot.
    Golf hotel india.

leaving the insertion point after "india.", presses keys, types "#" and saves the text. Where "#" lands shows where the insertion point was; a selection is replaced by it. Each variant ran once. Below, `|` marks the insertion point after the keys.

## Moving

| Keys | Result | Rule |
|---|---|---|
| ← ← ← | `Golf hotel ind\|ia.` | one character left |
| ↑ | `Delta echo foxtr\|ot.` | one line up, keeping the horizontal position |
| ↑ ↑ | `Alpha bravo cha\|rlie.` | |
| ↑ ↑ ↑ | `\|Alpha bravo charlie.` | ↑ on the first line goes to the start of the text |
| ↑ → | `Delta echo foxtro\|t.` | |
| ↑ ↑ ↓ | `Delta echo foxtr\|ot.` | back to the same place |
| ⌥← | `Golf hotel \|india.` | to the start of the word; the full stop is passed over |
| ⌥← ⌥← | `Golf \|hotel india.` | |
| ⌥← ×4 | `Delta echo \|foxtrot.` | crosses into the paragraph before |
| ⌥← ⌥← ⌥→ | `Golf hotel\| india.` | ⌥→ goes to the end of the word |
| ⌘← | `\|Golf hotel india.` | start of the line |
| ⌘← ⌘→ | `Golf hotel india.\|` | end of the line |
| ⌘↑ | `Alpha bravo cha\|rlie.` | the top line in the window, keeping the horizontal position; not the start of the text |
| ⌘↑ ⌘↓ | `Golf hotel india.\|` | the bottom line in the window |
| Home | `Golf hotel india.\|` | Home and End do not move the insertion point |
| ⌘↑ End | `Alpha bravo cha\|rlie.` | |
| ⌥↑ | `Delta echo foxtrot\|.` | not understood yet (below) |
| ⌘↑ ⌥↓ | `Delta echo foxtrot\|.` | not understood yet |

"Keeping the horizontal position": the insertion point after "india." is 105 pixels from the left margin. One line up it lands at 101 pixels, before the "o" of "foxtrot" that spans 101 to 108; two lines up at 103, before the "r" of "charlie" that spans 103 to 109. Both fit "the left edge of the character under the position"; they also fit "the nearest character edge to a position one pixel further left". Which rule WriteNow follows is open.

## Selecting with Shift

Shift with a movement key extends the selection from where it started; the far end moves.

| Keys | Result |
|---|---|
| ⇧← ⇧← ⇧← | `Golf hotel ind\|` (selected "ia.") |
| ⇧↑ | `Delta echo foxtr\|` (selected from there to the end) |
| ⇧⌥← | `Golf hotel \|` |
| ⇧⌥← ⇧⌥← | `Golf \|` |
| ⇧⌘← | `\|` at the start of the third paragraph |
| ⇧⌘↑ | `Alpha bravo cha\|` (to the end selected) |
| ⇧← ⇧← ⇧→ | `Golf hotel india\|` (selected only the full stop: the selection shrank back) |

With a selection, ← puts the insertion point at its start and → at its end (after ⇧⌥←: `Golf hotel \|india.` and `Golf hotel india.\|`).

## Deleting

| Keys | Result |
|---|---|
| Delete (backspace) ×2 | `Golf hotel indi\|` |
| ⌘↑, then forward delete (⌦) ×2 | `Alpha bravo cha\|ie.` |
| ⌥Delete at the end of the text | no change |

## Open questions

- What ⌥↑ and ⌥↓ do: from the end of the text, ⌥↑ put the insertion point before the full stop of the second paragraph, and so did ⌥↓ from the first line.
- Whether ⌥Delete deletes forward (which would change nothing at the end of the text) or does nothing.
- Which rule keeps the horizontal position on ↑ and ↓; how long a line ↑ and ↓ remember it.
- ↑ and ↓ in a paragraph of several lines; ⌘↑ and ⌘↓ in a document longer than the window.
