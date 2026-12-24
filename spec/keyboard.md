# Keyboard: moving the insertion point and selecting

Observed in WriteNow 4.0.2 on System 7.5.5 with an extended keyboard, untitled document, Geneva 12. Experiments K1, K2 and K4 each ran once per variant.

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

**⌘↑ on the first line.** With the insertion point already on the text's first line, ⌘↑ moves it to the start of the text. Seen in experiment S1 (spec/find.md), whose one-line text ends with the insertion point after it: in all eleven variants that pressed ⌘↑ there, what was typed or found next started at the start of the text. ⌘↓ on the last line goes to the end of the text in the same way (K4 down3).

**Keeping the horizontal position.** ↑, ↓, ⌘↑ and ⌘↓ put the insertion point at the character edge nearest to a remembered horizontal position; a tie goes to the right edge (K2 optup3, topoptdown). The position is the one the insertion point had before the first vertical move, and it is kept over several of them: after "india." it is 100 pixels from the margin, and ↑ ↑ ↑ ↑ from there lands on lines 7, 6, 5 and 4 at the edge nearest to 100 pixels each time (`discotheques pr|ovide`, `jumping frogs c|an`, `mountains). Pac|k`). K4 tried what makes WriteNow forget the position, with "Alpha bravo charlie.", "Hi" and "Golf hotel india." and ↑ before and after it: ← and →, ⌘← and ⌘→, typing, deleting and a click do; Bold, another size, ⇧↑ followed by ↓ and Page Up do not. ⌘↑ in K2 lands at `The quick brown| fox`: the edge at 101 pixels, not the one at 94 on the left of the "n" under 100.

**The first and the last line, and a wrapped line's end** (K9, each variant once). ↑ on the first line goes to the start of the text and ↓ on the last one to its end (first, last). ⌘→ on a line that wraps goes before the space it wraps at, so that the insertion point stays on that line, and a second ⌘→ leaves it there (end, endtwice); ⌘← then goes to the line's start (endstart).

**⌥↑ and ⌥↓** move one line up or down like ↑ and ↓ and then on to a word boundary: inside a word, to its end; at the start or the end of a word or at the paragraph's end (K7 align-oup), nowhere; anywhere else, to the start of the next word. Words are those of ⌥← and ⌥→ below: "3.14", "2,5" and "e-mail’s" are one word each (K4 words1 to words8). From the end of the text: ⌥↑ gives `discotheques provide|`, again `jumping frogs can|` (the horizontal position is kept here too), again `waltzing nymph |for` (the edge nearest 100 pixels is after "nymph", between words). From the first line ⌥↓ gives `wizards quietly |hex`, again `judges my vow (|and`; from the start of the first line `|wizards`.

**What a word is.** Experiment K3 (run once; one variant again after keys were lost while typing) adds "Don’t stop: it’s 3.14 or 2,5 and e-mail’s fine;  two  spaces." as a third paragraph, puts the insertion point at its end or at the start of the second paragraph with a click, and presses ⌥← or ⌥→ one to twelve times. Words are the same as for a double click ([mouse.md](mouse.md), "Double and triple clicks"). ⌥← goes to the start of the word before the insertion point, passing over everything else; ⌥→ to the end of the word after it.

M4 went through two short texts full of such signs in both directions (arrows, arrowsleft, arrows2, arrowsleft2, each once; the core replays them). ⌥→ has a quirk: when it passes a full stop that joins nothing, it passes the character after it too, so that a word of one letter there is skipped. From the start of "e.g. this" it stops after "e" and "this", and in "U.S.A. five" after "U" and "five"; ⌥← stops before each letter.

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

Home, End, Page Up and Page Down scroll the window and leave the insertion point where it was (K4, K5; spec/screen.md, "Scrolling").

## ⌘↑ and ⌘↓ in a long document (K4, K5)

K4 opened a document of 80 numbered lines, longer than the window, pressed keys and typed "#"; K5 photographed the window after each key. The document opened with line 1 at the window's top and line 33 the lowest of which something showed.

- ⌘↓ goes to the last line of which any part shows in the window, ⌘↑ to the first. That line then shows whole.
- With the insertion point already on that line, the window first moves a page further (as Page Down and Page Up do), and the insertion point goes to the line that is then the last or the first. When no line shows there, as after a page break that leaves most of a page white, it moves on by as much until one does (T20 dragpage, dragcolumn: ⌘↑ from the first line of page 2, whose page 1 has one line; each once).
- On the last line of the text ⌘↓ goes to its end, on the first line ⌘↑ goes to its start.
- "In the window" is what shows at that moment: after Page Down, End or Home the insertion point comes to where the window is (K4 page1, pagebottom, endup, home).
- When ⌘↓ in a short document reaches the last line, that line comes to the window's top (K5 short).

## Quotation marks (K9)

With curly quotation marks chosen ([dialogs.md](dialogs.md), Preferences), " and ' typed open after the start of a paragraph, a space, a non-breaking space, a tab and the brackets ( [ { and <, and close everywhere else: after letters, digits, dashes and all the other signs that were tried, / - = + * : . , _ & @ # $ % ^ ~ | – — (signs, tab, digits: "‘90s" and "rock ‘n’ roll" come so too). A mark of the other kind right after an opening one opens as well: “‘a’ ‘b’” and ‘“c” “d”’; a second one of the same kind closes: “” (nested). What follows the insertion point does not matter (edited). Each once; the core replays all of it.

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

With a selection, ← puts the insertion point at its start and → at its end (after ⇧⌥←: `Golf hotel \|india.` and `Golf hotel india.\|`), and ⌥← and ⌥→ do the same: they go no word further.

The other keys go on from the selection (K7: seven ways to select times ten keys, each once; the core replays them):

- After a selection with the mouse, Select All or an alignment key, those that go back (↑, ⌥↑, ⌘↑, ⌘←) go on from its start and those that go forward (↓, ⌥↓, ⌘↓, ⌘→) from its end, also when it was dragged backwards.
- After a selection with Shift they go on from the end that moved: with "juliet ki" selected backwards, ↓ goes to the line below at the place under "juliet" (wordback-down). That is why ⇧↑ followed by ↓ comes back to the same line (K4 shiftup).

## Deleting

| Keys | Result |
|---|---|
| Delete (backspace) ×2 | `Golf hotel indi\|` |
| ⌘↑, then forward delete (⌦) ×2 | `Alpha bravo cha\|ie.` |
| ⌥Delete at the end of the text | no change |
| ⌥Delete after "The" | `The\|quick`: the space after the insertion point is deleted |
| ⌥Delete in `The qui\|ck` | `The qui\|k` |

⌥Delete deletes forward, one character, like ⌦.

## A character typed while Tab is held (LD1)

A character typed before the Tab key is let go does not come after the tab: it fills the tab's room, a *leader*, as the dots between a dish and its price. LD1 typed "one" at the stop at 2", held Tab while it pressed other keys, let go and typed "two"; 42 variants, each once after a fresh boot, saved and photographed. What the leader looks like is in [layout.md](layout.md).

- Any character will do: a full stop, a letter, a capital, a bullet (⌥8). A space, saved as a non-breaking one, and a Return, saved as itself, show nothing.
- Each further character makes one more tab, with itself as the leader: ". - ." during one Tab makes three tabs, and so does "abc" (three, word). Who types fast makes one by accident: the first letter of the next word before Tab is let go.
- A character typed after Tab was let go is text (later). It makes no difference how long Tab is held before or after the character (hold, holdafter). Tab does not repeat while it is held, as other keys do (holdtab, holdx).
- ⇧Tab and ⌥Tab do the same (shift, option). Tab with ⌘B leaves a plain tab and turns bold on (bold); with ← a plain tab, the insertion point before it (left).
- In a table's cell Tab goes to the next cell and the character is typed there (cell); held, it goes on from cell to cell (cellhold). ⌥Tab with a character makes a tab with a leader in the cell (cellopt).
- The step is Typing, one with what is typed before and after it (undo, undotab). Delete takes the tab with its leader away (gone), and so it does while Tab is still held (delete). Typed over, copied and pasted it is as any character (retype, plain, copy).
- Change Case leaves a letter that is a leader as it is (case). Count… passes over the tab: "one……two" is one word of six characters (count, [count.md](count.md)).

The core replays 38 of the logs to the same text and leaders.

## Return, Tab and Delete with another key held (K6)

Typed between words in a new document, once each: ⇧Return and ⌥Return end the paragraph as Return does, ⇧Tab and ⌥Tab put in a tab, and ⇧Delete deletes backwards. There is no way to start a line without a new paragraph. The keypad's Enter does nothing, nor do ⌘Return and ⌘Enter. (In a table's cell Tab and ⇧Tab go to the next cell and the one before.) ⇧ with ⌦ and ⌥Delete is untested; the core lets it change nothing.
