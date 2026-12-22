# Mouse: clicking and selecting

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, Geneva 12. Experiment M1 types K2's text (a paragraph that wraps over seven lines, then "Golf hotel india."), uses the mouse, types "#" and saves the text with WriteNow's line breaks, so the result shows what was selected or where the insertion point was. Each of its 31 variants ran once. WriteThen's `core/src/navigate.rs` replays all 31 and gives the same text.

In the lab the paper's left edge is at screen x 1, so text with the default 1" margin starts at x 73, and the lines are 16 pixels apart: the first line's letters run from y 67 to 78, its baseline is at 76.

## One click

A click puts the insertion point at the character edge nearest to the pointer. "w" of "brown" covers x 156 to 167: clicks at 156, 157 and 161 put the insertion point before it, at 162, 163 and 166 after it. "m" of "jumps" (215 to 226): 220 before, 221 after.

- Right of a line that wraps, the insertion point goes to the end of its last word, before the space the line ends with (clicks at x 530 and x 600 on the first line).
- Left of the text, it goes to the start of the line (x 30 on the second line).
- Right of the last line, and anywhere below the text, it goes to the end of the text.
- Lines: clicks at y 80, 81 and 82, below the first line's letters, all went to the second line. A first line from y 64 to 79 fits this and the baseline at 76; where exactly one line's area ends is not yet measured.

## Double and triple clicks

A double click selects the word under the pointer: a run of letters, digits and hyphens, without the spaces around it. "well-known" is one word, whether the click is on "well", on "known" or on the hyphen. A double click on a space or on a comma selects just that character.

A triple click selects the whole paragraph, with its paragraph mark: typing then replaces the paragraph and joins the text to the next one.

## Extending

- Shift-click extends the selection from where the first click was to the click, forwards and backwards. A second Shift-click moves the same end: from a click in "brown", Shift-click on the third line and then Shift-click before "lazy" on the first line leaves "wn fox jumps over the " selected.
- Dragging selects the same as clicking at the start and Shift-clicking at the end.
- After a double click, dragging and Shift-clicking extend by whole words: double click on "brown" and drag into "lazy" selects "brown fox jumps over the lazy".

## Open questions

- Digits with a comma ("12,345") and apostrophes in a double click: the variants meant for "12,345" hit "grab" on the fourth line (a wrong y in the script), which fits the rule but says nothing about digits.
- A double click on a run of several spaces; a triple click followed by a drag.
- Which line a click exactly between two lines goes to, in other fonts and sizes and with taller lines.
- A click exactly halfway between two edges.
- What ⌘-click and ⌥-click do.
