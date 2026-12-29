# Tables

Experiments T1 to T25 and TH1, some 500 variants, each run once after a fresh boot unless something else is said, in a new document or (most of them) in one WriteThen made and WriteNow opened; logged, photographed, saved and (T1c, T2, T4d, TH1, P20) printed to PostScript. The core replays the logs of 453 of them and makes the same tables as WriteNow saved. The file format is in [file-format.md](file-format.md) ("Table records").

All of it was measured, or measured again, in an emulator without the JIT (from 2026-12-23). With the JIT WriteNow miscounted in tables, and an earlier version of this page described that ([harness/README.md](../harness/README.md), "Pitfalls").

## Insert Table

- Format ▸ Insert Table (⇧⌘T) opens its dialog ([dialogs.md](dialogs.md)): eight formats to click, *Columns:* (5, selected) and *Rows:* (3); Tab goes from one field to the other.
- OK puts the table at the insertion point. In an empty paragraph, that paragraph stays before the table and a new empty paragraph in Body Style follows it (T1 default, small and the formats); in a paragraph with text, the paragraph is split there, the table between the two halves (T1 midtext: "The quick ", the table, "brown fox jumps.").
- Then every cell is selected, drawn inverted, and a palette of nine tools stands right of the table (at x 458 to 485, from y 68 to 312 in an 800 by 600 screen, the tools 26 pixels apart from y 89). See "The palette" below.
- A new table is as wide as the column allows: each of n columns ⌈468/n⌉ points, the cells sharing their lines (T1c: 2 to 8 columns). A row is 22 points high for Table Style's one line of Geneva 12, 16 points: 6 points more than its text.
- A table taller than a page is refused: Insert Table with 2 columns and 60 rows gave the alert "This operation cannot be completed, because it would make the table too tall to fit on the page." with a stop sign and OK, and no table (T2 long). On US Letter, whose pages have room for 631 points, 31 rows (652) were still made and 32 (673) not (T20 rows28 to rows33).
- A row is added while the table is no taller than those 631 points afterwards. The 31st, with Tab from the last cell or with tool 2, gave the alert "The selected rows cannot be added to the table, because it would make the table too tall to fit on the current page." (rowsup, rowsup29, rowstool). Typing asks nothing: Return five times in the last of 30 rows made the table taller than the page (rowstext).
- On paper and in the window a table stays on one page with the paragraph after it ([printing.md](printing.md), "Tables on pages").

The eight formats, as the cells of a 2 by 2 table (T1c) and of a 3 by 3 one (T2 for 7 and 8):

| Format | Picture | Cells |
|---|---|---|
| 1 | a grid | every cell with its four lines |
| 2 | rows, dots between the columns | no line between the columns |
| 3 | columns, dotted rows | no line between the rows |
| 4 | dotted grid | no lines |
| 5 | a heading row over the grid | the first row one cell as wide as the table |
| 6 | a black heading row | as 5, the heading black, text typed in it white (T1 f6, T2 heading) |
| 7 | a heading row and an empty first column | as 5; the first column below the heading is one cell (T2 f7big) |
| 8 | a black heading and a black first column | as 7, the heading and the first column black (T2 f8big) |

## On the screen and on paper

- A cell is filled first, white or black, then its lines are drawn a pixel (on paper a point) wide inside its rectangle's edges; next cells overlap by one, so they share the line between them (T1c shots: a 2 by 2 table's lines at x 73, 306 and 539 and y 80, 101 and 122; the printouts: each cell's rectangle filled, then its lines).
- In a new document the table's left edge is at x 73 on screen and 72 points from the paper's edge (below, "Where a table stands"); it starts right below the paragraph before it.
- A cell's text is laid out in a box 3 points inside the cell, with Table Style's 4-point margins in it: in T1 cells "A1" starts 7 pixels right of its cell's left edge, the line's top 3 below the cell's top (baseline at 95 for a cell from 80); on paper "A1" stands at x 49 in a cell from 42 (T2 text). Text wraps within the box: a long cell text broke into two lines, and the row grew to 38 points (T2 text).
- Text in a black cell stays black: "Head" in format 6's heading was invisible on screen and on paper (T2 heading).
- On paper a line is a point wide, a thick one two lines side by side, a double one two lines with a point between them; a hairline is a quarter of a point wide and a dotted line half a point, at the top or the left of where a line would be (T4d print-s2, s4, s5, s6). Next to a double line a single one, and a double one's inner line, starts two points further in, so that the double line's white is not crossed. A dotted line starts a point in next to a line that is not dotted, and its dots go by the place on the page: with x and y in points from the paper's top left corner, black where x − 30, or y − 31, is even. The core's strokes equal all those of 18 printed tables (T1c, T2, T4d).

## Where a table stands

A table has a ruler of its own, as if it were a paragraph between the two around it. T7 (six variants, each twice, one three times), T18 (each variant once, those marked \* twice).

- A new table gets the ruler of the paragraph it is made in, and keeps it. Made below a paragraph with its left margin at 2 inches it stands at 2 inches, and as wide as that paragraph's margins allow (T7 both, right). When the margin of the paragraph above or below it is moved afterwards, the table stays where it was (T7 before, after, top).
- It stands as a line of text as wide as the table would: its left edge at the first line's indent (T7 first: with the margin at 1 inch and the first line at 2 it is as wide as from the margin, and reaches beyond the right one); centred and right-aligned between the margins when the paragraph was, half a point rounded down, and justified as left-aligned (T18 center\*, right\*, justify\*, of 311 points: x 151, 230 and 73). Wider than the room between its margins, a right-aligned one still ends at the right margin and a centred one reaches out on both sides (wideright, widecenter).
- The ruler, Paste Ruler and a paragraph style change the tables within the selection as they change its paragraphs (allright\*, allcenter\*, allmargin\*, allfirst\*, allpaste, allstyle\*: Header Style centres it), also one right before the selection's end (tobravo\*). The table keeps its width, and its cells their text's rulers. An edited Body Style and Page Setup's Ruler Reduction take it along (styleedit, reduction: at 50% it stands twice as far from the edge).
- Copied with the text around it, it keeps its ruler (copyall\*). Some copied cells become a table with Body Style's ruler, wherever their own table stood and whatever the paragraph they are pasted in: from a table at 2 inches they came to stand at 1 inch (cellsmoved), and at 2 inches in a paragraph at 1 inch when Body Style had its margin there (cells\*, cellsfirst, cellsbody).
- Text to Table gives the ruler of the first selected paragraph (convert, convertfirst). Table to Text forgets the table's: the lines have Body Style's (totext).

In the file the ruler is a paragraph format record right before the table's record ([file-format.md](file-format.md)). Until 24 December 2026 WriteThen neither read nor wrote it: it showed a table at the left margin of the paragraph after it, and saved one without a ruler of its own, which then stands like the paragraph before it, in WriteNow (T19 older-close, once) and in WriteThen. A table that had stood elsewhere has to be put back by hand in such a document.

## The palette

Nine tools, from the top. They are buttons: each acts on release over it; dragged from the palette into the table, none did anything, nothing showing during the drag (T3d, tools 1 to 6). The palette stands at the window's right while the insertion point is in a table and goes when it leaves (T3c out).

They act on the chosen cells: the one with the insertion point, or those a drag chose. "The rows" and "the columns" of those cells are the ones the rectangle round them spans, also when a drag began in a cell over two rows (T15 choosebeside).

| Tool | Picture | What it does | Undo |
|---|---|---|---|
| 1 | + and a column | empty copies of the columns go right of them, chosen, and the columns there move right (T8 first, second: A2 or B2 clicked in a table of two columns, 311 of 466 points wide). When that makes the table wider than the column: the alert "The selected columns cannot be added to the table, because it would make the table too wide to fit on the current page." (OK); the whole columns are chosen after it (T10 add, T14 toowide). Cells whose lines do not meet: [below](#where-the-cells-lines-do-not-meet) | Duplicate Column |
| 2 | + and a row | empty copies of the rows, as high as those, go below them, chosen; the rows below move down (T3e, T14 addrow, T10 add). What is typed goes into the first new cell, also where it is the only one: a row in a table of one column, a column in one of one row (T14 onecol, onerow, twice). A cell over one of the rows and one outside them is not copied but reaches down over the new rows (T15 addbeside, addbesidelow); one over a part of a row is ([below](#where-the-cells-lines-do-not-meet)) | Duplicate Row |
| 3 | − and a column | the columns go; those right of them move left and the table narrows; the first cell of the table is chosen afterwards, its text selected (T3 tool3, T14 delcol). A cell that reaches into them shrinks (T22) | Delete Column |
| 4 | − and a row | the rows go and those below move up; then as after tool 3 (T3 tool4, T14 delrow, delfirst). A cell over one of them and another shrinks (T15 delbeside, remove), as does one that ends or begins half way down them (T22) | Delete Row |
| 5 | scissors and a cell | each chosen cell is cut into two halves one above the other, the line between them at half its height, the lower one empty, both chosen; the rows then grow as the halves need (T3e cuth, T14 tallcut, tall3cut, T15 cutshort, cutlong). Other cells of the row stay whole beside the two | Split Cells Horizontally |
| 6 | a cell and scissors | each chosen cell is cut into two halves side by side sharing a line, the right one empty, both chosen (T3e cutv: B2, 155–311, became 155–234 and 233–311; T14 widecut, wide3cut: again and again) | Split Cells Vertically |
| 7 | a roll of tape | joins the chosen cells into one, with all their paragraphs, from left to right and row by row (T10, T13): the first one's fill, top and left line, the last one's right and bottom line (T10 filled); its text is selected afterwards ("z" replaced it, T10 type), also when it is not the table's first cell (T22 midmiddle). Dimmed with one cell chosen, or when a joined cell that is not chosen lies between them (T22 overjoin) | Merge Cells |
| 8 | a palette | a pop-up of the Color palette's 88 swatches, 8 across and 11 down, in the same order (from x 480 to 564, y 260 to 366; each 8 pixels square inside 1-pixel lines, column k's middle at x 490 + 9k and row r's at y 270 + 9r); the colour fills the chosen cells: the first swatch of the second row filled the four cells a drag from A1 to B2 chose (T3e fill4) dark red (0x4444, 0, 0), saved as a new colour, index 8, in the cells' and the table record's fill | Set Cell Background |
| 9 | a grid | on release, the Borders dialog (below) | Set Cell Border |

Tool 4 with all rows spanned and tool 3 with all columns give the alert "This operation will delete the entire table, because an entire row or column is selected." (Cancel, OK); its OK removes the table (T3c delrow, delcol, T14 colcancel). One whole row of three goes without it (T14 rowcancel). Undo brings the table back as it was (T5 undoadd to undohalf); the cell chosen is then the one saved as chosen in the file opened (T10 undo, T4c undo). The step of the whole table is "Undo Delete Row" or "Undo Delete Column", after the tool (US2 undowhole).

Footnotes whose references are in cells go with them (US2, 16 variants, each once; the core replays them): with the row or the column removed, the whole table, the cells cleared or cut, and the table deleted with the text around it. Only that last one asks. Undo brings them back, and the notes below get their numbers again (undorow, undocol, undoclear, undocut, undowhole, undoacross). Merged cells and Table to Text keep them (merge, totext).

### Where the cells' lines do not meet

Cells cut in two (tools 5 and 6) or joined (tool 7) leave a table whose lines in one column are not at the height of those in the next. T22 took rows and columns away from such tables and copied them, 18 of its variants, each run twice with the same result; the core replays them all. What the chosen cells span goes, or is copied, and the other cells keep to these rules, down as across:

| A cell that | when the rows go (tool 4) | when they are copied (tool 2) |
|---|---|---|
| lies in them | goes | gets an empty copy |
| lies over all of them and more | shrinks by their height | reaches over the copies too |
| begins above and ends half way down them | ends where they began | stays; the part in them gets an empty copy |
| begins half way down them and ends below | keeps what is below, and begins where they began | ends with them, with its text; an empty copy, as high as the whole cell was, begins as far down the new rows |

- With C1 to C3 joined and cut in two, the line between them at 32 points, between rows at 21 and 42: without row 2 it meets the one between A1 and A3 (midmiddle); without C's upper half A1 and B1 are gone, and A2 and B2, of which 10 points were left, take the 21 they need (midupper); without the lower half likewise A3 and B3 (midlower). Row 2 copied gives column C four cells beside the four of the others (midadd).
- With A1 and A2 joined, and B2 and B3: without the first, B's cell stands beside A3 in the one row left, its text kept (pairfirst); without the second, A's beside B1 (pairsecond); two rows copied (pairadd). The same with cells joined or cut across, and columns (acrossfirst, acrosssecond, wideleft, widemiddle, wideright, wideadd, half).
- The rows then grow as their cells need (grownupper, grownlower, grownright, grownend).

## The rows' heights

- A cell needs its text's height and 6 points: 22 for one 16-point line, 38 for two (T1 cellret). A row is as high as its cells need, and grows with a cell typed in.
- A cell over several rows that needs more than they have shares the difference by their heights: over rows of 21 and 21 points (without the shared lines) one that needs 69 made them 34 and 35 (T10 four); 37, 21 and 21 became 39, 23 and 23 for 85 (T14 tall). From the top, each gets ⌊n · h / H⌋ of the n points still to give among rows H high in all, the last what is left. The bands so filled lie between every two lines of the table, also those a cut made beside a row (T14 tall3cut, tallercut, line for line). The cells have their turn row by row, from the left: in bands of 44 and 9 points a cell that needed 69 made them 57 and 12 before the cell below it in the next column made the 12 its 21 (T22 grownlower).
- When a cell comes to need less, its rows shrink the same way, but not below what the other cells need: 41 and 44 became 33 and 36 for 69 (T15 fourback); 34 and 35 became 21 and 22, and 54 and 31 became 37 and 22, where C1 and C2 needed 21 and 21, or 37 and 21 (four, shrinkpast: the last row gets what is left of the sum of those needs, then each at least its own). A row beside a cell over two rows keeps what that cell needs (besidefull).
- Only an edit that makes a cell need less shrinks a row: the empty copy of a row of two lines kept its 38 points, also when a letter was typed in it (T10 add, T15 copied).
- Page Setup's Fractional Widths may take a cell's text another number of lines (T23: a text in Times 12 of one line without them and of two with them, in the first of two rows; `on` twice, the others once). Turned on, the row grew from 22 to 38 points as the dialog closed, and Undo made it 22 again; turned off, the text went back to one line and the row kept its 38. The core does the same with every table of the document.
- An updating date or time is as wide in a cell as what it shows, and the row as high as that makes it (T24, in the same table; `insert` three times, the others once). Put in behind the nearly full line the date came on a line of its own and the row grew from 22 to 38 points, as with the same date as Fixed Text; Undo made it 22 again. A document whose row had the height of the line without the date (`open`) had one of 38 points as soon as it was opened, and when it was saved after a letter. With Show Markers the date's icon stayed on the second line, and a letter typed behind it too. The core makes such rows higher when the shell tells it the date and time, first as a document opens; that counts as no change to it. A row stays as high when a later date is shorter.
- With Show Markers the icons of a cell's text show there too, and what they push over the cell's inner edge is cut off (T23 shown; [screen.md](screen.md)): WriteNow cuts through a letter, WriteThen leaves out the letters that do not fit as a whole.

## The Borders dialog

Tool 9 opens a dialog headed "Borders:" (T4, in an opened 3 by 3 table; T3b). In an 800 by 600 screen its frame runs from x 284 to 514; Cancel is at 396,322 and OK, the default, at 468,322.

- A picture of the chosen cells stands in the middle, from x 322 to 443 and y 196 to 283, with a sample of text (four grey lines) in each cell, and their lines drawn as the cells have them: a box for one cell (T4 open), a box cut into four for several, also for a row of three (T4 four, T4c row, nine).
- Marks point at the edges: ▼ above the picture at each vertical edge (x 321 and 442; with several cells also at the middle, 381), ▶ left of it at each horizontal edge (y 195 and 282; with several also 238).
- A solid mark means that the edge takes the style chosen next, a hollow one that it does not. The outer edges start solid, the middle ones hollow (T4 open, four). A click near an edge turns its mark over (at 381,195 the top one, at 321,238 the left one), a second click turns it back; a click in the middle of a cell did nothing (T4 top, left, twice, inside). A click up to 5 pixels from the picture's line counted, one 6 to 9 pixels from it did not, inside and outside alike; in the corner the top edge's mark turned over (T4d reach, reach2, once each).
- The outer marks are the edges round the chosen cells; the middle marks are the lines between them (T4g upright, T4c middle).
- The cells next to the chosen ones change along, but keep only the line on the edge itself: beside B2's new lines, A2's right, C2's left and B3's top were gone after None, a hairline after Hairline, dotted after the dotted line, and still a plain line after the thick and the double one (T4b s1 to s6). What such a cell draws further in stays: B2's thick left line lost only the pixel on the edge when A2 got None (T4c neighbour).
- The dialog opens with the marks as they were at the last OK: the top one was still hollow (T4c mixed). A Cancel does not keep them (T4f marks).
- The styles picked are the only change: B2 had thick lines, then A1 to B2 were chosen and OK pressed without a style, and all lines stayed (T4c mixed). Cancel after picking a style changed nothing (T4c again), nor did turning marks over and pressing OK (T4 top, left, inside, twice).
- OK selects the text of the one chosen cell (T4 top, T4b s3); Undo, named "Undo Set Cell Border", puts the lines back (T4c undo).
- The button right of the picture (x 468 to 498, y 214 to 244), showing lines, pops up six styles, each 16 pixels high from y 215 (middles 222, 238 … 302), left edge at x 497: None, Hairline, a line, a thick line, a double line, a dotted line (T4 button).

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

- Tab goes to the next cell, in rows from left to right, and selects its text, an empty cell being highlighted as a whole inside its lines (T1 cells, T3 tabend, photographed after each Tab). ⇧Tab goes to the cell before in the same way (T2 shifttab); in the first cell it does nothing (T14 tabback).
- Tab in the last cell adds one row, a copy of the last one as tool 2 makes it, and goes to its first cell (T3, T3b, T3c and T14 tabend).
- Return in a cell starts a new paragraph in the cell, and its row grows (T1 cellret).
- The mark that ends a cell's last paragraph can be selected, though nothing follows it: a drag to 6 pixels or more past the text's end, a triple-click and Tab take it along, and the highlight then runs to the box's right edge; a drag to the text's end, a double-click and ⇧⌘→ do not. Copied so, the text pasted elsewhere, also below the table, has an empty paragraph after it (T11 past, triple, tab; exact, header, styled). With only the mark selected, → goes to its end, not to the next cell (T15 uneven).
- Select All in a cell selects the whole main text, the table with it; copied and pasted after it, the document had the table twice (T11 all). Pasted into a cell, WriteNow stopped with a system error (T11 allcell); see [deviations.md](../docs/deviations.md).
- → at the end of the text before the table goes to the start of the first cell, from the end of a cell to the start of the next; ← at the start of the text after it to the end of the last cell (T5 right, left). ↓ from the text above went to the first row's cell at the same horizontal position, then to the one below it (down).
- ⌥→ at a cell's end goes to the start of the next cell, ⌥← at its start to the start of the last word of the cell before, and ⌥↓ goes to the cell below and there on to the end of the word (T20 cellopt, optleft, optleftword, celloptdown). ⌘→ goes to the end of the cell's line, and ⌘↑ and ⌘↓ stay in the cell: with one line in it nothing moves (cellcmd, cellcmdup, cellcmddown; each once).

## Margins in a cell

T21, 44 variants, each run at least twice with the same result, in documents WriteThen made; the core replays them all. Cells of 60, 94, 150, 160, 200 and 250 points, and eight styles with margins of ½, 1 and 2 inches, equal and unequal, their first line at the margin, further in and further out.

**What there is room for.** A cell's rulers count from its left line to its right one, a point less than its width *w*: in a cell of 94 points the right marker of a margin of 0 stands at 93 (drag). A style that is chosen, or a ruler that is pasted, comes into the cell so (four, five, wide, paste):

- The left margin is put at most at *w* − 1, and so is the first line. The right margin's place, *w* − 1 less the margin, is put at least at 0.
- If the left margin then stands right of the right one, the two change places, as when one is dragged past the other ([ruler.md](ruler.md)). The first line stays where it is.
- Tab stops, alignment and spacing come as they are.

| Style: left, first line, right | in 60 points | in 94 | in 150 | in 200 | in 250 |
|---|---|---|---|---|---|
| 36, 36, 36 | 23, 36, 23 | 36, 36, 36 | as it is | as it is | as it is |
| 72, 72, 72 | 0, 59, 0 | 21, 72, 21 | as it is | as it is | as it is |
| 144, 144, 144 | 0, 59, 0 | 0, 93, 0 | 5, 144, 5 | 55, 144, 55 | 105, 144, 105 |
| 72, 72, 36 | 23, 59, 0 | 57, 72, 21 | as it is | as it is | as it is |
| 36, 36, 72 | 0, 36, 23 | 21, 36, 57 | as it is | as it is | as it is |
| 36, 72, 36 | 23, 59, 23 | 36, 72, 36 | as it is | as it is | as it is |
| 72, 36, 72 | 0, 36, 0 | 21, 36, 21 | as it is | as it is | as it is |
| 144, 36, 36 | 23, 36, 0 | 57, 36, 0 | 113, 36, 5 | as it is | as it is |

The file has these margins; the style keeps its own. The same goes for:

- a second style after the first: nothing is left of the first one's margins (again);
- Paragraph Styles ▸ Remove, and the style of the paragraphs that follow a deleted one (remove, deletefit);
- the style that Return brings by Next paragraph use (nextfit). A plain Return copies the paragraph's margins (next);
- the main text, where the column is the width: in columns of 306 points 200, 250, 200 became 106, 250, 106 (body). A column's width is a whole number of points: in four columns on paper 595 points wide, 148 each, 144, 144, 144 became 4, 144, 4 (T22 body4), and in five on 612, 122 each, 72, 72, 72 became 50, 72, 50 (body5; each twice).

**Several chosen cells** all get the margins that the first of them has room for: beside a cell of 60 points one of 160 got 0, 59, 0, and after one of 150 the cell of 60 got the whole inch (chosen, mixed). A margin dragged on the ruler goes by the first cell's width too, and is then the same in all of them (dragmixed).

**What leaves the margins alone:** opening a document, typing in the cell, cutting it in two with tool 6, and giving the style other margins, which the cells then get as they are (opened, retype, split, splitmore, edited). Add to Style, on the other hand, takes the paragraph's narrowed margins into the style, and the text outside the table in that style follows (add).

**Where the lines break.** The text's box is 3 points inside the cell on both sides, so that with margins of 0 a cell of 94 points has room for 88: 17 letters of 5 points (edges). Where the margins leave no room each line gets one letter. The first line, though, runs from its own place to the left margin if that is further right than the right one, but no further than the box: in a cell of 64 points with margins of 72, sixteen letters of 5 points took 8 lines with the first line at 10, nine of them in the first, and 13 with it at 36, four in the first; with the left margin at 44 a single letter (hangrows, hanging, splitmore). The text is not drawn beyond the box.

## Pasting in a cell

Text from the main text (T21, as above; cells of another document's text: PA1, [editing.md](editing.md)):

- Only the text comes. Every paragraph of it, and the one it is pasted in, gets the style of the paragraph it is pasted in with that style's ruler, as it fits the cell: what was changed by hand in the ruler is gone, also after a single word (pasteword, pastelines, pasteinto, pastefit). The cell's other paragraphs stay as they are (pastefit). Over several chosen cells this is so for those that get text (pastemany).
- Words get no space before them (clickword, freshword), and the mark at the end of what was copied does not come along: no empty paragraph after it (mainline, freshline, clicklines).

From a cell to a cell it goes as in the main text: with the space, with the mark, and with the cell's ruler; pasted at the start of a paragraph the first of several paragraphs brings its own ruler (cellword, cellline, celltab). The empty paragraph after a mark at the cell's end keeps the ruler the cell had there.

What WriteThen assumes: text from a header, a footer, a note, another document or another program goes as that of the main text.

## Choosing cells

- A click in a cell puts the insertion point there and chooses it: it is saved with state 1, the others with 0 (T3c click). So do Tab and typing.
- A drag across cells chooses the rectangle of cells between them, drawn inverted inside their lines, their text white (T3c drag, dragrow; T3d selrow); past the table's bottom it keeps the last ones (T15 uneven). A joined cell that reaches out of the rectangle is not chosen, and the chosen ones copied without it close up: with A2 to C2 joined, a drag from A1 to A3 chose those two, which were pasted as a table of A1 above A3; with B1 to B3 joined, one from A1 to C1 gave a table of A1 beside C1 (T22 overwide, overtall, each once; the pasted cells are saved with state 4, not 5). The tape was grey then, and a click on it did nothing (overjoin, once). A Shift-click in another cell does the same (T5 sclick, T4h sclick).
- ⇧→ at the end of a cell's text chooses the cell and the one to its right, and each ⇧→ after it one more, up to the row's end; ⇧← then lets go of the last one again (T20 cellshift, grow2, grow3, growback). ⇧← at the start, and ⇧↑ and ⇧↓ in the first and the last line, do the same in their directions, and together they choose rectangles (growleft, growup, cellshiftdown, growdown); with text of the cell selected up to its end it goes the same way (growmid), and with ⌥ too (growopt). Where there is no cell further on nothing happens, and never does the choice leave the table (growout, growoutup). Of cells chosen with the mouse the key moves the side it points to: after a drag from A1 to B2, ⇧→ takes in column C, and ⇧← changes nothing (dragright, dragleft, shiftclickleft); a Shift-click after the keys goes from the first cell again (growthenclick). What is typed then replaces the text of all of them, in the first. Each once; the core replays them.
- Several chosen cells are saved with state 5 while they show as chosen, with 1 after the insertion point has left the table. Right after Insert Table, or after tool 2, all new cells are so chosen (T1 default and midtext, T1c, T3c).
- In an opened document the choice is saved only with an edit: B2 clicked, the Borders dialog opened and cancelled, and C3 was still the cell with state 1, as in the file opened (T4 cancel, once); after the dialog's OK, even without a style, it was B2 (T4 top).

With several cells chosen (T12 and T25, A1 to B2 of the 3 by 3 table, each once; T5):

| Command | Effect |
|---|---|
| typing, Return | empties them all; the text goes into the first, then the only one chosen (T5 celltype, T12 return) |
| Backspace, ⌦ | empties them; the insertion point goes into the first (T5 cellbs, T12 delete) |
| Edit ▸ Clear, Cut | empties them; they stay chosen (T12 clear, T5 cellcut), and their rows stay as high as they were (US2 clear, cut) |
| Copy | takes them as a table: pasted into the main text it comes after the paragraph, all its cells chosen, and with an empty paragraph in Table Style after it (T5 cellcut); pasted into a cell, their texts come as paragraphs (cellcopy) |
| Paste | empties them all and spreads what is pasted over them (below); they stay chosen (T12 paste; PA1) |
| Font, Size, Style, Change Case, Paragraph Styles, the ruler | all their text (T12 font, case, parastyle, center, left150; T8 bold) |
| Character Styles: a style, No Character Style, and New… with its OK | all their text (T25 charapply, charnone, charnew); they stay chosen |
| Remove, of Character Styles and of Paragraph Styles | all their text loses what was changed by hand (T25 charremove, pararemove); they stay chosen |
| Add to Style | the first one's paragraph style takes its look: Table Style became italic, and with it the text of every cell (T25 adding) |
| Copy Ruler, Copy Font-Size-Style | the first one's, also after a drag back to it (T25 copyfwd, copyback, lookfwd, lookback) |
| ← and → | to the start of the first, to the end of the last (T12 left, right) |
| ↑ and ↓ | to the cell above the first, and below the last: with B2 to C3 of three rows chosen to B1, and to the paragraph under the table (T20 chosenup, chosendown) |
| Tab and ⇧Tab | to the cell after the last one, and to the one before the first (T12 tab, T20 chosentab, chosenback) |
| Insert New Footnote | the reference goes before the first one's text (T12 note) |
| Page Number | as typing (T12 page) |

## Text to Table

While text is selected, Insert Table is called Text to Table (⇧⌘T). Its dialog, "Text To Table:", has the eight formats, Cancel and OK (its first picture's middle at (315, 216), the rows 28 pixels apart, the buttons at y 283). T16: 19 variants, each once in a new document; the core replays all of them, formats included.

- A row for each selected paragraph, also an empty one (blank), and a cell for each piece between tabs; as many columns as the paragraph with the most has, the cells without a piece empty (tabs, ragged, lines, six). The columns are as wide as Insert Table's: ⌈w/n⌉ points, w the width between the first paragraph's margins (margins).
- The selection is taken as it is, not widened to whole paragraphs: with "two" of "one two three" selected, "one " stays before the table and " three" after it (word); from inside "a→b" to inside "c→d" the pieces were "", "b" and "c", and "→d" stayed after the table (part). A selection that ends at the start of a paragraph gives no row for that one, and no empty line comes there (middle).
- What is left before and after keeps its ruler; an empty line has the format of the text beside it (bold, allbold, times).
- The cells' paragraphs are in Table Style and without tabs; a centred line comes left-aligned (ruler, margins). The characters keep their formats. In the first table made since WriteNow was started their margins are 0, so that the text stands 4 points further left than in a table from Insert Table; after any other table was made, in this document or another, also one that was undone or deleted, they are Table Style's 4 points (T20 table, tableabove, tabletwice, tablegone, tablenew, tabletwicenew, tableundo). WriteThen always gives them those 4 points ([deviations.md](../docs/deviations.md)).
- What else is in the text (T20, each once; the core replays them): a footnote's reference and a header's marker stay in their cells, with the note and the header (note, header); a horizontal line is a paragraph and gets a row (line); a page or column break is gone (break, column); and a table is taken apart, each of its rows a row between those of the lines above and below it (table).
- In the heading of the formats 5 to 8, one cell, the pieces of the first line become paragraphs (format, times: format 6); in a black cell the text becomes white.
- All cells are chosen afterwards: "z" typed emptied them and went into the first (typed). The step is "Undo Text to Table" (undo).

## Table to Text

Format ▸ Table to Text is dimmed unless the insertion point or the choice is in a table (T9 text; Insert Table is dimmed there instead). T9: each variant once, in an opened document of "above", a 3 by 3 table and "below"; the core replays all of them, formats included.

- The whole table becomes text, also with one or two cells chosen (cell, pair): a line for each row, a tab between its cells ("A1→B1→C1"). An empty cell leaves nothing between its tabs (blank).
- A cell of several paragraphs breaks the line at each of them: with "A1", "q" in A1 the lines are "A1" and "q→B1→C1" (lines). A1 to B2 joined into one cell gave "A1", "B1", "A2", "B2→C1", "C2" and the third row: a cell goes on the line of the cell before it when their upper edges are at the same height, and starts a line otherwise (merged; cut, whose lower half, empty, came as an empty line after "A2→B2→C2").
- The lines are in Body Style with its ruler, whatever the rulers in the cells and of the paragraphs round the table; the characters keep their formats, and a tab has that of the text before it (rulers).
- The new lines are selected, with the last one's mark (cell). The step is "Undo Table to Text"; Undo puts the table back with the insertion point in the cell where it was (undo).
- With the table within a larger selection, from "above" to "below", the item is not dimmed, and choosing it ended WriteNow with a system error (across, once; [deviations](../docs/deviations.md)).

**Pasting over several chosen cells** (PA1 tabs-22 to rich-22, 15 variants, each once; the core replays them). What is pasted has rows and columns: text has a row for each paragraph, with its pieces between tabs as columns, as many in each as the paragraph with most of them has; copied cells have those of their table.

- Row *r*, column *c* of it goes into the chosen cell in row *r*, column *c* of the chosen ones. What has no cell of its own goes into the last one of its row, and the rows that are left over into the last row. Three lines of "a", "b" over 2 by 2 cells gave "a" and "b", and below them "c" and "e", "d" and "f"; over the first two cells of a row, "a", "c" and "e" in the one and the rest in the other.
- Several pieces in one cell are paragraphs of it, the empty ones too (marks-22).
- Chosen cells beyond what was pasted are empty afterwards (tabs-33, tabs-24). One word goes into the first (word-22), four lines without tabs into the two cells of the first column (lines-22).
- The pieces take the ruler of the cell and keep their characters: "Bravo", 18 points and right-aligned, was 18 points and left-aligned (rich-22). A footnote comes along (note-22).
- The rows grow but do not get lower: a row of two lines emptied so kept its height (tabs-joined).
- With one cell chosen, the text goes into it as it is, with its tabs (tabs-one).

## Tables in headers, footers and notes

A table pasted into a header, a footer or a note goes in as a table, with the text around it (PA1 table-head, table-foot, table-note, each once). It shows in the Header/Footer or Footnote view and on the pages, stands as in the main text, and counts for the height of the header or footer.

TH1 (39 variants, each once) made such tables with Format ▸ Insert Table, or pasted them, and worked in them. In a header, a footer and a note a table does what it does in the main text:

- A click, the arrows, Tab and ⇧Tab go into its cells and out of them, Tab past the last cell makes a row, and rows grow with their text, the header with them (insert-head, insert-foot, insert-note, tab, grow, arrows, arrowsback, right, left).
- The palette stands beside it, and its tools do the same to it, tool 1 with the alert that the table would be too wide (tool1 to tool7). Cells are chosen by dragging, and ⌘B and the ruler change them (chosen, center).
- Table to Text and Text to Table work (totext, totable). Table to Text gives the lines Body Style, not Header Style.
- ⌘B on a selection from the text before it to the text after it leaves its cells as they are (shift).
- ⌘A and Backspace take it away with the text (gone). ⌘Z takes back what was typed or what a tool did, also from Document View (undo, undotool).
- Insert New Footnote does nothing in its cells (notein).
- Cells still chosen when Document View comes back stay chosen (chosen, tool2).

The core's session replays all of them to the same document.

## Selecting past a table

T20 (each once; the core replays them) selected in "alpha bravo", a table and "below", and typed "#" over it. A selection never ends inside a table that it did not begin in:

- A drag from "alpha" down into the table, whatever the row or the column, selects to the end of the line above it with its mark. Typing there leaves the mark, and the table stays (dragin, dragdeep, dragright, dragbig). A Shift-click in the table selects to the same place without the mark (shiftin).
- A drag from "below" up into the table selects the whole table and the text to where the drag began. Typing, or Backspace, removes both and leaves the paragraph above as it was: "alpha bravo", "#ow" (dragup, dragupdeep, bigup, upback). Copy and Paste take the table and the text along (upcopy); Bold changes the text, not the cells (upbold). A Shift-click there selects from the end of the line above, so that typing joins the two lines: "alpha bravo#ow" (shiftup).
- ⇧↑ from the line below goes to the line above the table, and ⇧↓ the other way, keeping the horizontal position; typing then takes the table away and joins the two lines: "alp#ow" (keysup, keysdown, keyup1, keydown1). ⇧← from the start of the line below takes the table alone, and ⇧→ from the end of the line above only that line's mark (keyleft, keyright).

## Left out

- What the higher bits of a line style mean (0x80 on a hairline and on every line inside a table; 0x20 and 0x40 on a hairline). WriteThen writes the same ones as WriteNow in every experiment, and draws the same lines.
- Whether a dotted line's black pixels in the window go by the place in the table or in the window: it moves dots by a pixel. On paper they are WriteNow's.
- The margins of 0 in the first table of Text to Table (above).
