# Tables

Experiments T1 (14 variants), T1c (13), T2 (7) and T3 (10), each variant once in a new document after a fresh boot, logged, photographed, saved and (T1c, T2) printed to PostScript. T1 first ran all its variants in one boot; the Mac froze after format 6's OK there, and the variants from format 5 on were run again, one boot each. The file format is in [file-format.md](file-format.md) ("Table records").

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

The tools, from the top, as T3 found them with the selection Insert Table leaves: every cell stays selected for the tools even after typing in the first cell.

| Tool | Picture | With every cell selected (T3) |
|---|---|---|
| 1 | + and a column | the alert "The selected columns cannot be added to the table, because it would make the table too wide to fit on the current page." (OK) |
| 2 | + and a row | two new rows below the table, selected: as many as were selected |
| 3 | − and a column | the alert "This operation will delete the entire table, because an entire row or column is selected." (Cancel, OK) |
| 4 | − and a row | the same alert |
| 5 | scissors and a cell | not understood: the first column selected, a cell's outline drawn below the table |
| 6 | a cell and scissors | not understood |
| 7 | (dimmed) | nothing |
| 8 | a palette | a pop-up of 88 swatches in 8 columns and 11 rows, like the Color palette (at x 482 to 560, y 260 to 364) |
| 9 | a grid | pressed, it showed no menu |

## Typing in cells

- Tab goes to the next cell, in rows from left to right: "A1", Tab, "B1", Tab, "A2", Tab, "B2" filled a 2 by 2 table so (T1 cells).
- ⇧Tab goes to the cell before and selects its text: "A1", Tab, "B1", ⇧Tab, "<" left "<" in the first cell (T2 shifttab).
- Return in a cell starts a new paragraph in the cell, and its row grows: "A1", Return, "more" made the first row 38 points high (T1 cellret).
- Tab selects the next cell's text; an empty cell so selected is highlighted as a whole, inside its lines (T3 tabend, photographed after each Tab).
- Tab in the last cell, with every cell still selected from Insert Table, added two rows and put the insertion point at the start of the first cell (T3 tabend; T2 tabend alike, where "Z" typed then went before "A1"). T3b repeats it after a click in the last cell.

## Open questions

- The palette's tools; selecting cells; deleting, cutting and pasting a table; Undo.
- Tab past the last cell, and the tools, with one cell chosen by a click (T3b).
- How many rows fit on a page before the alert.
- Where the table goes when the paragraph has other margins (the core puts its left edge at the left margin of the paragraph after it).
- What the table record's fields mean; they vary from run to run.
