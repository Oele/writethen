# Keyboard: moving the insertion point and selecting

Observed in WriteNow 4.0.2 on System 7.5.5 with an extended keyboard, untitled document, Geneva 12. Experiments K1 and K2 each ran once per variant.

Experiment K1 types three short paragraphs,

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
| ⌥↑ | `Delta echo foxtrot\|.` | one line up, then to the end of the word (below) |
| ⌘↑ ⌥↓ | `Delta echo foxtrot\|.` | one line down, then to the end of the word |

Experiment K2 does the same with a first paragraph long enough to wrap over seven lines (L1's text) and "Golf hotel india." after it, and saves the text with WriteNow's line breaks, so the line of each result is known.

**⌘↑ on the first line.** With the insertion point already on the text's first line, ⌘↑ moves it to the start of the text. Seen in experiment S1 (spec/find.md), whose one-line text ends with the insertion point after it: in all eleven variants that pressed ⌘↑ there, what was typed or found next started at the start of the text. ⌘↓ on the last line presumably goes to the end in the same way; S1 pressed it only with the insertion point already at the end.

**Keeping the horizontal position.** ↑, ↓, ⌘↑ and ⌘↓ put the insertion point at the character edge nearest to a remembered horizontal position; a tie goes to the left edge. The position is the one the insertion point had before the first vertical move, and it is kept over several of them: after "india." it is 100 pixels from the margin, and ↑ ↑ ↑ ↑ from there lands on lines 7, 6, 5 and 4 at the edge nearest to 100 pixels each time (`discotheques pr|ovide`, `jumping frogs c|an`, `mountains). Pac|k`). ⌘↑ in K2 lands at `The quick brown| fox`: the edge at 101 pixels, not the one at 94 on the left of the "n" under 100.

**⌥↑ and ⌥↓** move one line up or down like ↑ and ↓ and then on to a word boundary: inside a word, to its end; between words, to the start of the next word; at the start of a word, nowhere. From the end of the text: ⌥↑ gives `discotheques provide|`, again `jumping frogs can|` (the horizontal position is kept here too), again `waltzing nymph |for` (the edge nearest 100 pixels is after "nymph", between words). From the first line ⌥↓ gives `wizards quietly |hex`, again `judges my vow (|and`; from the start of the first line `|wizards`.

**What a word is.** Experiment K3 (run once; one variant again after keys were lost while typing) adds "Don’t stop: it’s 3.14 or 2,5 and e-mail’s fine;  two  spaces." as a third paragraph, puts the insertion point at its end or at the start of the second paragraph with a click, and presses ⌥← or ⌥→ one to twelve times. Words are the same as for a double click (spec/mouse.md): letters and digits, with a hyphen, an apostrophe, a full stop or a comma between two of them joining them into one word. ⌥← goes to the start of the word before the insertion point, passing over everything else; ⌥→ to the end of the word after it.

| Keys | Stops, in order |
|---|---|
| ⌥← from the end | `\|spaces.`, `\|two`, `\|fine;`, `\|e-mail’s`, `\|and`, `\|2,5`, `\|or`, `\|3.14`, `\|it’s`, `\|stop:`, `\|Don’t`, then into the paragraph before: `Golf hotel \|india.` |
| ⌥→ from the paragraph's start | `Don’t\|`, `stop\|`, `it’s\|`, `3.14\|`, `or\|`, `2,5\|`, `and\|`, `e-mail’s\|`, `fine\|`, `two\|`, `spaces\|`, then the end of the text after the full stop |
| ⌥← in `over 12,3\|45` | `over \|12,345` |
| ⌥→ in `over 12\|,345` | `12,345\| hazy` |
| ⌥← in `well-kn\|own` | `\|well-known` |
| ⌥→ in `well\|-known` | `well-known\|` |

| Keys | Result |
|---|---|
| Control-↑ | as ↑ |
| Page Up | no change, like Home and End |

Home does scroll: in Document View it showed the top of the first page, its header included (MK3, once). The core sets the scroll to 0 for it.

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
| ⌥Delete after "The" | `The\|quick`: the space after the insertion point is deleted |
| ⌥Delete in `The qui\|ck` | `The qui\|k` |

⌥Delete deletes forward, one character, like ⌦.

## Open questions

- ⌘↑ and ⌘↓, Page Up and Page Down in a document longer than the window.
- Which actions reset the remembered horizontal position (← and →, typing, deleting, a click).
- Whether ⌥↑ and ⌥↓ use the same words as ⌥← and ⌥→ (likely; only letters were tested).
