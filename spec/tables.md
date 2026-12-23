# Tables

Experiments T1 (14 variants), T1c (13), T2 (7), T3 (10), T3b (9), T3c (11) and T3d (8), each variant once in a new document after a fresh boot, logged, photographed, saved and (T1c, T2) printed to PostScript. T1 first ran all its variants in one boot; the Mac froze after format 6's OK there, and the variants from format 5 on were run again, one boot each. The file format is in [file-format.md](file-format.md) ("Table records").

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

## The palette

The tools, from the top, as T3 found them in a 2 by 2 table with the selection Insert Table leaves (every cell, also after typing "A1" in the first), and T3b after a click in A1 and typing "A1" there. Both gave the same but for tool 8.

| Tool | Picture | What it did (T3, T3b) |
|---|---|---|
| 1 | + and a column | the alert "The selected columns cannot be added to the table, because it would make the table too wide to fit on the current page." (OK); the table spans the column's whole width |
| 2 | + and a row | two new rows below the table, selected (their cells saved with state 1) |
| 3 | − and a column | the alert "This operation will delete the entire table, because an entire row or column is selected." (Cancel, OK) |
| 4 | − and a row | the same alert |
| 5 | scissors and a cell | not understood: on the screen the first column inverted and a cell's outline below the table; saved, B1 and B2 as one cell two rows high, a cell under A2 outside the table, and a record of the table's kind (1, state 2, no lines) inside the table, spanning the second row, followed by a cell over B2 |
| 6 | a cell and scissors | the cells unchanged; the table record's rectangle saved as the right column's (left 233) |
| 7 | (dimmed) | nothing |
| 8 | a palette | a pop-up of the Color palette's 88 swatches, 8 across and 11 down, in the same order (from x 480 to 564, y 260 to 366; each 8 pixels square inside 1-pixel lines, column k's middle at x 490 + 9k and row r's at y 270 + 9r); the first swatch of the second row filled A1 alone (T3b) dark red (0x4444, 0, 0), saved as a new colour, index 8, in the cell's and the table record's fill |
| 9 | a grid | on release, a dialog "Borders:" with a sample of text, two ▼ above it, two ▶ left of it, a button showing lines, Cancel and OK |

Clicked, the tools act on the whole table, whatever cells are chosen (T3c, a 3 by 3 table):

- Adding rows (tool 2) added as many rows as the table had, three, below the last, and selected them, after a click in B2, after a drag across the second row, and after a click below the table first (T3c addrow, dragrow, out).
- Removing rows or columns (tools 4, 3) after a click in B2 gave the alert that the whole table would go; its OK removed the table (T3c delrow, delcol).
- The scissors cut at the table's middle: tool 5 after a click in B2 left a record of the table's kind from y 32 (half of 64) to the bottom, B2 and a new cell below it selected, and A2 and C2 two rows high; tool 6 after a drag across A1 and B1 made the table record's rectangle the left half (right 234) and put a record of the table's kind over the right half (from 233), the cells unchanged (T3c split, merge). T3b's scissors in a 2 by 2 table cut at y 21 and x 233 alike.

Dragged from the palette into the table, to B2 or to the line under it, no tool did anything: nothing showed during the drag, the table was saved unchanged, and a row chosen before stayed chosen (T3d, tools 1 to 6, with the cells holding their names). The palette's tools are buttons that act on release over them. T3e tries them in a table WriteNow opened from a file.

Adding rows makes the table record's rectangle grow by twice the rows' height: two rows of 21 points took its bottom from 43 to 127, while the cells end at 85 (T3, T3b tool 2 and tabend); three rows took a 3 by 3 table's from 64 to 190 (T3c). The text after the table starts at the record's bottom, so 42 points of white show below the cells (T3b, the empty paragraph's insertion point at y 207 against the last line at 164).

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
- Tool 8's colour fills the chosen cells only: after a click in A1, A1 alone (T3b fill8).

## Open questions

- The palette's tools; selecting cells; deleting, cutting and pasting a table; Undo.
- How the row, column and scissors tools are meant to be used (T3d drags them).
- The Borders dialog.
- How many rows fit on a page before the alert.
- Where the table goes when the paragraph has other margins (the core puts its left edge at the left margin of the paragraph after it).
- What the table record's fields mean; they vary from run to run.
