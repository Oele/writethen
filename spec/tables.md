# Tables

> **Being corrected (2026-12-23).** Much of what is odd below came from the emulator, not from WriteNow: the lab ran Basilisk II with its JIT, which made WriteNow miscount in tables ([harness/README.md](../harness/README.md), "Pitfalls"). Known to be wrong: the state in which the tools "act on the whole table", the number of rows Add Rows adds, the table record growing by twice the rows' height, and tool 7 doing nothing (it joins the chosen cells). All experiments are being run again without the JIT.

Experiments T1 (14 variants), T1c (13), T2 (7), T3 (10), T3b (9), T3c (11), T3d (8), T3e (8), T3f (4), T4 to T4h (T4 has 8, T4h 11) and T5, each variant once after a fresh boot in a new document (T3e, and T4 to T5: in one WriteThen made, opened), logged, photographed, saved and (T1c, T2) printed to PostScript. T1 first ran all its variants in one boot; the Mac froze after format 6's OK there, and the variants from format 5 on were run again, one boot each. The file format is in [file-format.md](file-format.md) ("Table records").

## Insert Table

- Format ▸ Insert Table (⇧⌘T) opens its dialog ([dialogs.md](dialogs.md)): eight formats to click, *Columns:* (5, selected) and *Rows:* (3); Tab goes from one field to the other.
- OK puts the table at the insertion point. In an empty paragraph, that paragraph stays before the table and a new empty paragraph in Body Style follows it (T1 default, small and the formats); in a paragraph with text, the paragraph is split there, the table between the two halves (T1 midtext: "The quick ", the table, "brown fox jumps.").
- Then every cell is selected, drawn inverted, and a palette of nine tools stands right of the table (at x 458 to 485, from y 68 to 312 in an 800 by 600 screen, the tools 26 pixels apart from y 89). See "The palette" below.
- A new table is as wide as the column allows: each of n columns ⌈468/n⌉ points, the cells sharing their lines (T1c: 2 to 8 columns). A row is 22 points high for Table Style's one line of Geneva 12, 16 points: 6 points more than its text.
- A table taller than a page is refused: Insert Table with 2 columns and 60 rows gave the alert "This operation cannot be completed, because it would make the table too tall to fit on the page." with a stop sign and OK, and no table (T2 long). A table thus always fits on one page; the core puts it on a page whole.

The eight formats, as the cells of a 2 by 2 table (T1c) and of a 3 by 3 one (T2 for 7 and 8):

| Format | Picture | Cells |
|---|---|---|
| 1 | a grid | every cell with its four lines |
| 2 | rows, dots between the columns | no line between the columns |
| 3 | columns, dotted rows | no line between the rows |
| 4 | dotted grid | no lines |
| 5 | a heading row over the grid | the first row one cell as wide as the table |
| 6 | a black heading row | as 5, the heading black |
| 7 | a heading row and an empty first column | as 5; with three columns no cells in the first column below the heading, with two a white first column |
| 8 | a black heading and a black first column | as 7 with the heading black; with two columns the first column's cells black |

## On the screen and on paper

- A cell is filled first, white or black, then its lines are drawn a pixel (on paper a point) wide inside its rectangle's edges; next cells overlap by one, so they share the line between them (T1c shots: a 2 by 2 table's lines at x 73, 306 and 539 and y 80, 101 and 122; the printouts: each cell's rectangle filled, then its lines).
- The table's left edge is at the text's left margin, x 73 on screen and 72 points from the paper's edge; it starts right below the paragraph before it.
- A cell's text is laid out in a box 3 points inside the cell, with Table Style's 4-point margins in it: in T1 cells "A1" starts 7 pixels right of its cell's left edge, the line's top 3 below the cell's top (baseline at 95 for a cell from 80); on paper "A1" stands at x 49 in a cell from 42 (T2 text). Text wraps within the box: a long cell text broke into two lines, and the row grew to 38 points (T2 text).
- Text in a black cell stays black: "Head" in format 6's heading was invisible on screen and on paper (T2 heading).
- On paper a line is a point wide, a thick one two lines side by side, a double one two lines with a point between them; a hairline is a quarter of a point wide and a dotted line half a point, at the top or the left of where a line would be (T4d print-s2, s4, s5, s6). Next to a double line a single one, and a double one's inner line, starts two points further in, so that the double line's white is not crossed. A dotted line starts a point in next to a line that is not dotted, and its dots go by the place on the page: with x and y in points from the paper's top left corner, black where x − 30, or y − 31, is even. The core's strokes equal all those of 18 printed tables (T1c, T2, T4d).

## The palette

Nine tools, from the top. They are buttons: each acts on release over it; dragged from the palette into the table, none did anything, nothing showing during the drag (T3d, tools 1 to 6, to B2 or to the line under it; a row chosen before stayed chosen). The palette stands at the window's right while the insertion point is in a table and goes when it leaves (T3c out).

What they do to the chosen cells, in a 3 by 3 table that WriteThen made and WriteNow opened, with B2 chosen by a click or cells chosen by a drag (T3e):

| Tool | Picture | What it does |
|---|---|---|
| 1 | + and a column | adds columns; a table as wide as the column leaves no room: the alert "The selected columns cannot be added to the table, because it would make the table too wide to fit on the current page." (OK) (T3, T3c; in a narrower table, untested) |
| 2 | + and a row | as many empty rows as the chosen cells span go below them, copies of their last row, chosen; the rows below move down (B2: one row between the second and the third) |
| 3 | − and a column | the columns the chosen cells span go; the columns right of them move left and the table narrows (B2: the table 311 points wide, A and C left); every cell is chosen afterwards |
| 4 | − and a row | the rows the chosen cells span go and the rows below move up; every cell is chosen afterwards |
| 5 | scissors and a cell | each chosen cell gets an empty cell below it in a new row, both chosen; the other cells of that row reach down over the new row, and the rows below move down (B2: B2 21–43 and a new cell 42–64; A2 and C2 21–64; the third row 63–85) |
| 6 | a cell and scissors | each chosen cell is cut into two halves side by side sharing a line, the right one empty, both chosen (B2, 155–311: 155–234 and 233–311) |
| 7 | (dimmed) | nothing |
| 8 | a palette | a pop-up of the Color palette's 88 swatches, 8 across and 11 down, in the same order (from x 480 to 564, y 260 to 366; each 8 pixels square inside 1-pixel lines, column k's middle at x 490 + 9k and row r's at y 270 + 9r); the colour fills the chosen cells: the first swatch of the second row filled the four cells a drag from A1 to B2 chose (T3e fill4) dark red (0x4444, 0, 0), saved as a new colour, index 8, in the cells' and the table record's fill |
| 9 | a grid | on release, the Borders dialog (below) (T3b, T4) |

With a whole row or a whole column chosen, tools 3 and 4 give the alert "This operation will delete the entire table, because an entire row or column is selected." (Cancel, OK) (T3e selrow: the second row chosen by a drag, tool 4); its OK removes the table (T3c delrow, delcol).

**In a table inserted or edited since the document was opened**, tools 1 to 6 act on the whole table, as on one cell as large as the table record, whatever cells are chosen; tool 8 still fills the chosen cells (T3b fill8). In a document just opened they go by the chosen cells only with one cell clicked, once (T3e). Choosing cells is enough to begin the same state (T4h, and every drag in T4b to T4g fits):

- A second press of the mouse in the table: a click in A1 and then one in B2, or a Shift-click there, or a click in C3 and then a drag (T4h click2, click3, sclick, clickdrag). Tab to another cell counts as one too (keys).
- A drag whose choice changes twice on its way: from A1 over B1 to C1, also when it goes back to B1 (T4h back, threeadd, rowadd). A drag that jumps from A1 to C2 at once changes it only once (jump).
- After a drag that changed the choice once, tools 1 to 6 already take the whole table (T4h pairadd: with A1 and A2 chosen tool 2 added three rows; pairdel: with A1 and B1 chosen tool 3 gave the alert that the whole table would go), but the Borders dialog still goes by the chosen cells (T4d pair, T4h jump).

The edits that begin it: in an opened table, with B2 clicked again before it, tool 2 added three rows instead of one after a letter typed in B2, after tool 8's colour, after tool 2 itself and after the Borders dialog's OK, with a style and without (T4f type2, fill2, add2, border2, ok2, once each). In a table just inserted it was seen in T3, T3b (2 by 2) and T3c (3 by 3), after a click in a cell, after a drag across a row, and after a click below the table first:

- Tool 2 added as many rows as the table had, below it, chosen (T3c addrow, dragrow, out): each a copy of the row it stands for, without its text (T4f fill2: B2 dark red, and so was the middle cell of the second new row). Clicked again, it added as many as the table then had, six, below the table record's rectangle, which reached 62 points past the cells: they went there, leaving that space empty between the old and the new rows (T3f twice).
- Tools 3 and 4 gave the alert that the whole table would go (T3, T3c delrow, delcol); tool 1 the alert that the table would be too wide.
- The scissors cut the table record at its middle: tool 5 left a record of the table's kind from y 32 (half of 64) to the bottom, with B2 cut as above; tool 6 made the table record's rectangle the left half (right 234) and put a record of the table's kind over the right half (from 233), the cells unchanged (T3c split, merge; T3b alike at y 21 and x 233 in a 2 by 2 table).
- The state lasted through Save As onto another disk and through a second document opened and closed (T3f saved, window); opening the document again ended it (T3e).

Adding rows makes the table record's rectangle grow by twice the rows' height, also in an opened table (T3e addrow: one row of 21 points, 64 to 106, the cells ending at 85): two rows took a 2 by 2 table's from 43 to 127 (T3, T3b tool 2 and tabend), three a 3 by 3 table's from 64 to 190 (T3c). The text after the table starts at the record's bottom, so white shows below the cells (T3b, the empty paragraph's insertion point at y 207 against the last line at 164). Removing rows takes off only their height (T3e delrow: 64 to 43), and tool 5 adds only the new row's (T3e cuth: 64 to 85).

## The Borders dialog

Tool 9 opens a dialog headed "Borders:" (T4, in an opened 3 by 3 table; T3b). In an 800 by 600 screen its frame runs from x 284 to 514; Cancel is at 396,322 and OK, the default, at 468,322.

- A picture of the chosen cells stands in the middle, from x 322 to 443 and y 196 to 283, with a sample of text (four grey lines) in each cell, and their lines drawn as the cells have them: one chosen cell with lines all round showed a box (T4 open); four cells, A1 to B2, a box cut into four (T4 four). With the whole table chosen for the tools (a table just inserted, T3b), it showed no lines: the table record has none.
- Marks point at the edges: ▼ above the picture at each vertical edge (x 321 and 442; with two columns also at the middle, 381), ▶ left of it at each horizontal edge (y 195 and 282; with two rows also 238).
- A solid mark means that the edge takes the style chosen next, a hollow one that it does not. The outer edges start solid, the middle ones, with several cells, hollow (T4 open, four). A click near an edge turns its mark over (at 381,195 the top one, at 321,238 the left one), a second click turns it back; a click in the middle of a cell did nothing (T4 top, left, twice, inside). A click up to 5 pixels from the picture's line counted, one 6 to 9 pixels from it did not, inside and outside alike; in the corner the top edge's mark turned over (T4d reach, reach2, once each). T4b s1 showed which is which: after a click on the top edge, None took away B2's other three lines.
- With **one cell** chosen the edges are the cell's. The cells next to it change with it, but keep only the line on the edge itself: beside B2's new lines, A2's right, C2's left and B3's top were gone after None, a hairline after Hairline, dotted after the dotted line, and still a plain line after the thick and the double one (T4b s1 to s6).
- With **several cells** chosen by a drag that changed the choice once (see "The palette"), the outer marks are the edges round the chosen cells, and the cells next to them change along: None with A1 and B1 chosen took away the lines round the pair, C1's left line and A2's and B2's top lines, and left the line between A1 and B1 (T4d pair; alike T4d column, T4g inner, upright, T4h jump). The middle marks are the lines between the chosen cells, and the table record keeps the styles picked for them in its own lines: the upright one's right and left, the level one's top and bottom (T4g upright).
- With the choice changed more than once, the outer marks are the *table's* edges, not those of the cells chosen, and the middle marks every other line of the chosen cells. The thick line on the outer marks changed the left line of A2 and the right one of C2 with row 2 chosen (T4c row), all the way round with the whole table (nine), and None only the top and left lines of A1 to B2 (T4b fournone), though the picture showed all four gone, and only the right and bottom ones of B2 to C3 (T4d corner). With the upright middle mark solid too, the thick line went to the right and left lines of A and B, also to B's right, towards C (T4c middle). Cells not chosen did not change: C1's left line stayed plain. The table record keeps the outer marks' styles in its own lines.
- **In a table inserted or edited since the document was opened** (above) the marks are the table's edges with one cell chosen too, and the picture shows the table record's lines, at first none (T4c fresh, again, neighbour). The thick line in a table just inserted, B2 clicked, went to the table record alone, and nothing showed (fresh); None with A2 clicked, after B2 had been given thick lines, took away A2's left line, the only one on the table's edge (neighbour). OK then puts the insertion point into the first cell. Otherwise OK selects the text of the one chosen cell (T4 top, T4b s3).
- The dialog opens with the marks as they were at the last OK: the top one was still hollow (T4c mixed). A Cancel does not keep them, but it does begin the whole-table state: opened again after the top mark was turned over and Cancel pressed, the dialog had all four marks solid and a picture without lines (T4f marks).
- The styles picked are the only change: B2 had thick lines, then A1 to B2 were chosen and OK pressed without a style, and all lines stayed (T4c mixed). Cancel after picking a style changed nothing (T4c again).
- Undo, named "Undo Set Cell Border", puts the lines back (T4c undo).
- With the whole of the opened table chosen, the picture had no top and left lines at first, though the cells had them (T4c nine); with a row or four cells it had all. Why is *unknown*.
- The button right of the picture (x 468 to 498, y 214 to 244), showing lines, pops up six styles, each 16 pixels high from y 215 (middles 222, 238 … 302), left edge at x 497: None, Hairline, a line, a thick line, a double line, a dotted line (T4 button).
- Turning marks over and pressing OK, or Cancel, without a style changed nothing in the cells' lines (T4 top, left, inside, twice, cancel: all lines still [1, 0]).

Each variant of T4 to T4h ran once. The core replays them all to the same tables.

The saved byte of a line set through a middle mark has 0x80 added, and a hairline's loses 0x40 (T4c middle, T4e). Of a double line each cell then keeps only the pixel next to its edge, 0x82, so that with the cell on the other side it shows two lines with white on the edge between them; where it meets a double line along the table's edge it stops at that line's inner one (T4e in5).

| Style | Saved (first byte) | Through a middle mark | Beside it | On the screen, from the cell's edge inward |
|---|---|---|---|---|
| None | 0 | 0x80 | 0 | nothing |
| Hairline | 0xe1 | 0xa1 | 0x21 | one pixel, as a line |
| a line | 1 | 0x81 | 1 | one pixel |
| thick | 3 | 0x83 | 1 | two pixels |
| double | 5 | 0x82 | 1 | a pixel, a white one, a pixel |
| dotted | 0x11 | 0x91 | 0x11 | one pixel, every other one black: B2's at x 229, 231 … along its bottom and at y 103, 105 … down its sides |

The three low bits are the pixels drawn: 1 the one on the edge, 2 the next one in, 4 the third. Where two lines meet in a corner, the inner pixels stop at the other line's: thick lines all round make a frame, double lines one frame in another; the white of a double line cuts a plain line across its end (B2's double left line leaves the plain top line white at x 229). Between two chosen cells each draws its own, so that a thick line inside is three pixels wide (T4c middle). The core draws all seven of T4b's tables as WriteNow did, 7 by 7 pixels around each of B2's corners, and T4e's six, 5 by 5 where the lines inside meet.

## Typing in cells

- Tab goes to the next cell, in rows from left to right: "A1", Tab, "B1", Tab, "A2", Tab, "B2" filled a 2 by 2 table so (T1 cells).
- ⇧Tab goes to the cell before and selects its text: "A1", Tab, "B1", ⇧Tab, "<" left "<" in the first cell (T2 shifttab).
- Return in a cell starts a new paragraph in the cell, and its row grows: "A1", Return, "more" made the first row 38 points high (T1 cellret).
- Tab selects the next cell's text; an empty cell so selected is highlighted as a whole, inside its lines (T3 tabend, photographed after each Tab).
- Tab in the last cell adds rows as tool 2 does, as many as the table has, and puts the insertion point at the start of the first cell: two rows in a 2 by 2 table, with every cell still selected from Insert Table (T3 tabend; T2 tabend alike, where "Z" typed then went before "A1") and after a click in the last cell and typing "B2" there (T3b tabend); three in a 3 by 3 table after a click in C3 (T3c tab). The new cells are empty, white, with lines, 21 points high (sharing a line, 22 with it).

## Choosing cells

- A click in a cell puts the insertion point there; the cell is saved with state 1, the others with 0 (T3c click). Typing in a cell, and Tab or ⇧Tab to it, do the same (T1 cells, cellret; T2 text, shifttab).
- Right after Insert Table every cell is saved with state 5; a click below the table, no cell typed in, leaves them all 1 (T1 default and midtext, T1c).
- A drag across cells selects the rectangle of cells between them, drawn inverted inside their lines, their text white, and saves each with state 1: A1 to B2 chose four, A2 to C2 the second row (T3c drag, dragrow; T3d selrow).
- Tool 2 saves the rows it added with state 1 and the others with 0; Tab past the last cell saves the first cell with 1 (T3, T3c).
- Tool 8's colour fills the chosen cells only: after a click in A1, A1 alone (T3b fill8). In an opened table it then selected the one chosen cell's text, so that "z" typed next replaced it (T4f filltype, once).
- In an opened document the choice is saved only with an edit: B2 clicked, the Borders dialog opened and cancelled, and C3 was still the cell with state 1, as in the file opened (T4 cancel, once); after the dialog's OK, even without a style, it was B2 (T4 top); after Undo of the dialog, C3 again (T4c undo).

- With several cells chosen, Backspace empties them all and puts the insertion point into the first, which is then the only one chosen; typing does the same first (T5 cellbs, celltype).
- Copy with several cells chosen copies them as a table: pasted into the main text it came after the paragraph, 2 by 2 as the four cells were, all chosen (state 5) and with an empty paragraph in Table Style after it (T5 cellcut); pasted into a cell, their texts came as paragraphs, "C3A1", "B1", "A2" and "B2" (cellcopy). Cut left the cells empty and chosen, but WriteNow lost the first one's record there: its corner of the table was gone and "A1" stood in a paragraph of its own before the table in the saved file (cellcut, once). The core empties that cell like the others.
- A Shift-click in another cell chooses the cells between, as a drag does (T5 sclick, T4h sclick).
- → at the end of the text before the table goes to the start of the first cell, from the end of a cell to the start of the next; ← at the start of the text after it to the end of the last cell (T5 right, left). ↓ from the text above went to the first row's cell at the same horizontal position, then to the one below it (down).

## Open questions

- Undo of the tools other than the Borders dialog and of Insert Table (T5 undoadd to undoinsert); where typing goes after tool 2 (the core: into the first new cell); what the Style menu does with several cells chosen.
- What ends the whole-table state other than opening the document again; whether a second click in the same cell begins it, or one after a click outside the table, or moving within a cell (T4h twice, outside, arrow, textdrag, shiftin). (An edit outside the table does not begin it: with "x" typed after the table first, tool 2 still added one row, below the chosen cell's; T4f outside2, once.)
- What Undo does after Tab past the last cell has added rows (the core then has nothing to undo).
- Adding columns to a table narrower than the column.
- Whether a dotted line's black pixels go by the place in the table or in the window.
- What the higher bits of a line style mean (0x80 on a hairline and on every line inside a table; 0x20 and 0x40 on a hairline).
- How many rows fit on a page before the alert.
- Where the table goes when the paragraphs around it have other margins. The core puts its left edge at the left margin of the paragraph after it, but that is wrong for a pasted one: in T5 cellcut that paragraph had Table Style's 4 points and the table stood at 1 inch, like the paragraph before it.
- What the table record's fields mean; they vary from run to run.
