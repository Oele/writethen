# Mouse: clicking and selecting

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, Geneva 12. Experiment M1 types K2's text (a paragraph that wraps over seven lines, then "Golf hotel india."), uses the mouse, types "#" and saves the text with WriteNow's line breaks, so the result shows what was selected or where the insertion point was. M2 does the same with a third paragraph, "Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces." (the apostrophes typed as curly ones). Each of the 31 M1 and 18 M2 variants ran once. WriteThen's `core/src/navigate.rs` replays all of them and gives the same text.

In the lab the paper's left edge is at screen x 1, so text with the default 1" margin starts at x 73, and the lines are 16 pixels apart: the first line's letters run from y 67 to 78, its baseline is at 76.

## One click

A click puts the insertion point at the character edge nearest to the pointer; exactly halfway, after the character. "w" of "brown" covers x 156 to 167: clicks at 156, 157 and 161 put the insertion point before it, at 162, 163 and 166 after it. "m" of "jumps" (215 to 226): 220 before, 221 after. "r" of "brown" (143 to 149): 146, three pixels from either edge, after it (M2).

- Right of a line that wraps, the insertion point goes to the end of its last word, before the space the line ends with (clicks at x 530 and x 600 on the first line).
- Left of the text, it goes to the start of the line (x 30 on the second line).
- Right of the last line it goes to the end of the text.
- Below the text the insertion point goes to its end wherever the click is across: at x 100, under the first letters of "charlie", too (M3 belowone).
- Lines: a click belongs to the line whose area holds it, from the line's top to the next line's top. The first line runs from y 64 to 79: clicks at y 78 and 79 went to it, at 80, 81 and 82 to the second line. (With the baseline at 76, this is the line top and height of spec/layout.md.)
- A click with ⌘ or ⌥ held does the same as a click (M2 cmdclick, optclick).

## Double and triple clicks

A double click selects the word under the pointer: a run of letters and digits, without the spaces around it, in which a hyphen, an apostrophe, a full stop or a comma between two letters or digits also counts. One word each, wherever the click is in them, also on the joining character: "well-known", "Don’t", "e-mail’s", "12,345", "3.14", "2,5". Any other character is a word of its own: a double click on a comma after a word, on an opening parenthesis, or on one of two spaces in a row selects just that character.

Experiment M3 (19 variants, each once, replayed by the core) double-clicked beside the text:

- Right of a line's text a double click does the same as one click. "bravo" ended at x 146: at 142, 144, 145 and 146 it was selected, at 147, 148 and 200 the insertion point stood after it, with and without a paragraph below. On a line that wraps, far to the right, it stood after the last word, before the space. In a table's cell it is the same (ST9 newchar).
- Below the text, too, it puts the insertion point at the end.
- Left of a line it selects the line's first word, and between the header band and the text the text's first word (above; ST8 editnew).

A triple click below the text selects the last paragraph, one between the header band and the text the first (ruled, abovethree).

A triple click selects the whole paragraph, with its paragraph mark: typing then replaces the paragraph and joins the text to the next one.

## Extending

- Shift-click extends the selection from where the first click was to the click, forwards and backwards. A second Shift-click moves the same end: from a click in "brown", Shift-click on the third line and then Shift-click before "lazy" on the first line leaves "wn fox jumps over the " selected.
- Dragging selects the same as clicking at the start and Shift-clicking at the end.
- After a double click, dragging and Shift-clicking extend by whole words: double click on "brown" and drag into "lazy" selects "brown fox jumps over the lazy".
- What was done since the click does not change that. A Shift-click always extends the selection there is, or starts from the insertion point, by the unit of the last click: by characters after a click, by words after a double click and by paragraphs after a triple click. So it starts where typing, Delete, Return, Paste, an arrow key or Undo left the insertion point (US1 stype, stypeleft, sdel, sreturn, spaste, sarrow, skeys, sundo), and by whole words after a double click and then Bold, Copy, Cut, → or "X" typed over the word (sbold, sboldleft, sdcopy, scut, sdright, sdtype), by paragraphs after a triple click and Bold (stbold). In a new document's text, never clicked in, it starts at the insertion point too (sfresh). Each once; the core replays all sixteen.

## Past the end of a line, a paragraph or a cell

A drag past the end takes the line's last space, or the paragraph's mark, along (V7, 20 variants and four scans of 6 to 14 drags; T11 for cells):

- On a line that wraps, with half the space passed: at 538 pixels, not at 537, where the last word ended at 536 (scanline). The selection then ends at the start of the next line.
- At a paragraph's end, from 6 pixels past the text in Geneva 12 (at 116, not at 115, after a text up to 110: scan, scanend; alike in a table's cell, scancell) and 10 or 11 in Geneva 24 (at 124, not at 122, after 113: scanbig). What WriteNow measures there is not known; the core takes a third of the line's height.
- A triple click takes the mark along too; ⇧⌘→ to the line's end does not (triple, shiftend).
- The main text's last paragraph has no mark (last). A cell's last one has, though no text follows it ([tables.md](tables.md), "Typing in cells").

## Open questions

- What a drag with ⌥ held does.
- Whether a full stop or comma joins letters too ("e.g"), and other joining characters.
- A triple click followed by a drag.
- Clicks in lines of other heights, and in the spare space of a line taller than its text.
