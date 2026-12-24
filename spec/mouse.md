# Mouse: clicking and selecting

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, Geneva 12. Experiment M1 types K2's text (a paragraph that wraps over seven lines, then "Golf hotel india."), uses the mouse, types "#" and saves the text with WriteNow's line breaks, so the result shows what was selected or where the insertion point was. M2 does the same with a third paragraph, "Don't stop: it's 3.14 or 2,5 and e-mail's fine;  two  spaces." (the apostrophes typed as curly ones). Each of the 31 M1 and 18 M2 variants ran once. WriteThen's `core/src/navigate.rs` replays all of them and gives the same text.

In the lab the paper's left edge is at screen x 1, so text with the default 1" margin starts at x 73, and the lines are 16 pixels apart: the first line's letters run from y 67 to 78, its baseline is at 76.

M4 (docs of 30 lines and small ones, each variant once after a fresh boot) went into what makes a word, lines of other heights, drags with Option and Shift or after a triple click, and drags beyond the window. The core replays its logs and gives the same text, but for what [deviations.md](../docs/deviations.md) names; not those of the held drags, whose logs do not have how long the pointer was held.

## One click

A click puts the insertion point at the character edge nearest to the pointer; exactly halfway, after the character. "w" of "brown" covers x 156 to 167: clicks at 156, 157 and 161 put the insertion point before it, at 162, 163 and 166 after it. "m" of "jumps" (215 to 226): 220 before, 221 after. "r" of "brown" (143 to 149): 146, three pixels from either edge, after it (M2).

- Right of a line that wraps, the insertion point goes to the end of its last word, before the space the line ends with (clicks at x 530 and x 600 on the first line).
- Left of the text, it goes to the start of the line (x 30 on the second line).
- Right of the last line it goes to the end of the text.
- Below the text the insertion point goes to its end wherever the click is across: at x 100, under the first letters of "charlie", too (M3 belowone).
- Lines: a click belongs to the line whose area holds it, from the line's top to the next line's top. The first line runs from y 64 to 79: clicks at y 78 and 79 went to it, at 80, 81 and 82 to the second line. (With the baseline at 76, this is the line top and height of spec/layout.md.)
- That holds for lines of every height: with a click in each row of pixels, from the first line on, each went to the line that spec/layout.md gives that row, in lines of Geneva 12 and 24, of both together, and of 12 points with Flexible spacing of 32 and Fixed spacing of 32 and of 10 (M4 high1 to high4, 284 clicks). The room that spacing adds above or below a line's text belongs to that line, also for a double click, and so does the room above the small letters of a line that has large ones as well (within).
- Below the last line of a page whose text ends higher, at a column break, a click goes to the end of that line, wherever it is across (PA1 break-where, break-left).
- A click with ⌘ or ⌥ held does the same as a click (M2 cmdclick, optclick).

## Double and triple clicks

A double click selects the word under the pointer, without the spaces around it. "Under" includes the first pixel to the right of a character: at x 150 "foxtrot" was selected, though the space after it starts there (K7 word…, ten times).

What makes a word (M2; M4 chars1 to chars6 double-clicked beside, and on1 to on6 on, each character of Mac Roman between two pairs of letters; pairs, typed, noted, marked):

- letters and digits;
- everywhere, also at a word's start or end: `$`, `%`, `-`, `¢`, `£`, `¥`, the non-breaking space, the soft hyphen, a page number, a footnote reference and the marker of a header or footer. So a double click on the last word before a footnote reference takes the reference along, and typing over it asks "This operation will delete a header, footer, or footnote marker." (noted, marked, footmarked);
- an apostrophe, straight or curly, between two letters or digits: "Don’t" and "mm’55", not "’tis", "dogs’", "$’m" or "m’-m" (pairs2);
- a full stop before a digit: "3.14", ".5", "mm.55", but "e.g" is two words;
- a comma between two digits: "12,345", but "mm,mm" is two words.

It is one word wherever the click is in it, also on the joining character. Any other character is a word of its own: a double click on a comma after a word, on an opening parenthesis, or on one of two spaces in a row selects just that character. WriteNow also takes some accented capitals and other letters for signs of that kind; we do not ([deviations.md](../docs/deviations.md)).

In a footnote a double click on the first word selects the note's number with it, and typing then removes it, without a question (notefirst). The core keeps the number.

Experiment M3 (19 variants, each once, replayed by the core) double-clicked beside the text:

- Right of a line's text a double click does the same as one click. "bravo" ended at x 146: at 142, 144, 145 and 146 it was selected, at 147, 148 and 200 the insertion point stood after it, with and without a paragraph below. On a line that wraps, far to the right, it stood after the last word, before the space. In a table's cell it is the same (ST9 newchar).
- Below the text, too, it puts the insertion point at the end.
- Left of a line it selects the line's first word, and between the header band and the text the text's first word (above; ST8 editnew).

A triple click below the text selects the last paragraph, one between the header band and the text the first (ruled, abovethree).

A triple click selects the whole paragraph, with its paragraph mark: typing then replaces the paragraph and joins the text to the next one.

A drag that goes on from a triple click selects whole paragraphs, from the clicked one to the one under the pointer, downwards and upwards; a Shift-click afterwards too. To an empty paragraph, in the margin and below the text it is the same (M4 down, up, same, empty, below, left, thenshift).

## Extending

- Shift-click extends the selection from where the first click was to the click, forwards and backwards. A second Shift-click moves the same end: from a click in "brown", Shift-click on the third line and then Shift-click before "lazy" on the first line leaves "wn fox jumps over the " selected.
- Dragging selects the same as clicking at the start and Shift-clicking at the end, except past the end of a line or paragraph (below).
- With ⌥ held a drag does nothing else than without: there is no selecting of a block, nor of whole words, and a drag that starts in the selected text makes a new selection, also with ⌥: text cannot be dragged to another place (M4 opt, optback, optword, inside, insideopt).
- A drag with ⇧ held extends the selection there is, as a Shift-click at its end would (shift).
- A drag or Shift-click below the text runs to its end and one above it to its start, wherever the pointer is across (dragbelow, dragabove, shiftbelow, shiftabove).
- After a double click, dragging and Shift-clicking extend by whole words: double click on "brown" and drag into "lazy" selects "brown fox jumps over the lazy".
- What was done since the click does not change that. A Shift-click always extends the selection there is, or starts from the insertion point, by the unit of the last click: by characters after a click, by words after a double click and by paragraphs after a triple click. So it starts where typing, Delete, Return, Paste, an arrow key or Undo left the insertion point (US1 stype, stypeleft, sdel, sreturn, spaste, sarrow, skeys, sundo), and by whole words after a double click and then Bold, Copy, Cut, → or "X" typed over the word (sbold, sboldleft, sdcopy, scut, sdright, sdtype), by paragraphs after a triple click and Bold (stbold). In a new document's text, never clicked in, it starts at the insertion point too (sfresh). Each once; the core replays all sixteen.

## Past the end of a line, a paragraph or a cell

A drag past the end takes the line's last space, or the paragraph's mark, along; a Shift-click there does not (PA1 over-end, over-enddrag, over-endleft). For drags (V7, 20 variants and four scans of 6 to 14 drags; T11 for cells):

- On a line that wraps, with half the space passed: at 538 pixels, not at 537, where the last word ended at 536 (scanline). The selection then ends at the start of the next line.
- At a paragraph's end, from 6 pixels past the text in Geneva 12 (at 116, not at 115, after a text up to 110: scan, scanend; alike in a table's cell, scancell) and 10 or 11 in Geneva 24 (at 124, not at 122, after 113: scanbig). What WriteNow measures there is not known; the core takes a third of the line's height.
- A triple click takes the mark along too; ⇧⌘→ to the line's end does not (triple, shiftend).
- Before a table, a page break or a column break a drag past the end takes the line's mark along as elsewhere: typing over it joins the text to the line after the break, and leaves the mark before a table, which needs a paragraph above it (T20 dragtable, dragpage, dragcolumn, each once; more in [tables.md](tables.md), "Selecting past a table").
- The main text's last paragraph has no mark (last). A cell's last one has, though no text follows it ([tables.md](tables.md), "Typing in cells").

## A drag held beyond the window

With the pointer below the window's edge and the button down the window goes on scrolling, without the mouse moving, to the very end of the last page, and above it to the top of the first; the selection follows. A document of 80 lines was at its end within the second. On the window's last row of pixels it does not scroll (M4 scroll, scrollup, scrollnear, each once, photographed five times in five seconds). WriteNow goes as fast as the machine; WriteThen scrolls 36 points twenty times a second ([deviations.md](../docs/deviations.md)).

## Left out

- How fast WriteNow scrolled on a Mac of its time: no such Mac is at hand, and in the emulator it goes as fast as that can.
