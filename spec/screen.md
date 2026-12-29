# The document window

How WriteNow 4.0.2 shows a document's pages in its window. Experiment V1 (each variant once) opened 100 one-line paragraphs of Geneva 12 ("Line 001" …, 16-pixel lines) with different header and footer heights and Page Wrap Factors put in the file (as P4 and P11 did), and photographed the window as opened, scrolled to the top with ten clicks on the scroll bar's up arrow, after Go to Page… 2, and six arrow clicks above that. Screen positions are pixels on the lab's 800 by 600 screen, where one pixel is one point.

## Pages

The window's text area starts at screen y 60, below the ruler, and ends at 580. In it the pages lie one below the other, each as tall as the paper (792 for US Letter), with a grey band of 10 pixels between one page and the next: a black line, eight rows of a grey pattern, a black line. Nothing marks the first page's top.

A page's text starts the header's height and the Page Wrap Factor below the page's top edge: with the window scrolled to the top, the first line's top lay at:

| Header, footer, Page Wrap Factor | First page's first line | Second page's first line, below that page's top |
|---|---|---|
| 65, 65, 24 (a new document's) | 89 | 82 |
| 65, 65, 6 | 71 | 62 |
| 65, 65, 64 | 129 | 114 |
| 30, 30, 24 | 54 | 41 |
| 108, 65, 24 | 132 | 120 |
| 65, 108, 24 | 89 | 77 |

The second page's first line lies higher than the first page's by as much as it starts above the grid line of P1 to P9 (spec/printing.md): with a 631-point window, the 40th line starts at 624 in the column, 7 above the grid line at 631, and lies at 89 − 7 = 82. Every row of the table fits this: the column is cut into the windows of the printed pages, and each window is shown from the header and the factor below its page's top, the lines that start a little above it included. The rest of a page below its window is the footer and 7 points.

Go to Page… with 2 scrolls the window so that the second page's top edge lies at the top of the text area, the band just above it. Six clicks on the up arrow then showed the band at screen y 146 to 155 in every variant: each click scrolls 16 pixels.

## Headers, footers and footnotes

Experiment V2b (each variant once) opened two documents made by WriteThen's writer, 100 lines as in V1, one with the header "Page #" and the footer "- # -" (# the page number field), one with the footnote "Note one." on Line 010, went to page 2 and photographed the first page's end and the second's top.

- Each page shows its header and footer where the paper has them, with the page number field showing the page's number: "Page 2" had its baseline 60 below the second page's top, as on paper. The footer's lines lie one pixel lower than on paper: "- 1 -" had its baseline 740 below the first page's top.
- A page's footnotes show below its last line as they are printed, with the rule above them, but not moved by the centring (spec/printing.md): with the reference on Line 010, the first page ended with Line 038, the rule lay 701 below the page's top, from 72 to 190 across, and the note's baseline at 719. The second page's text then starts with Line 039, as on paper.
- The footnote reference shows its note's number, raised, in the text: "Line 010¹".

The core's page view adds these to the session's view as decorations: lines, the rules, and the cells of tables in them ([tables.md](tables.md)).

## Views (V2, V2c, V2d)

V2 (each variant once) opened a document with a header and footer and one with a footnote and used the View menu; V2c (once) made a header, a footer and a footnote in a new document with the Format menu's Insert New Header (⇧⌘H), Insert New Footer (⇧⌘F) and Insert New Footnote (⇧⌘N) and photographed the window and the View menu after each step; V2d (each once) saved such documents.

- The View menu begins with Document View (⌘D), Header/Footer View and Footnote View, the current one checked.
- Header/Footer View is enabled when the main text has a header or footer marker: not in a new document, and not in V2's documents, whose header and footer were the default ones that a new document already has (spec/file-format.md), which no marker brings in. Footnote View is enabled when the document has a footnote.
- Insert New Header switches to Header/Footer View with the insertion point in the new header's last paragraph; Insert New Footer, with the insertion point in the new footer's first paragraph; Insert New Footnote switches to Footnote View with the insertion point after the note's number. Document View brings the pages back, scrolled as they were.
- Chosen in the View menu (TH2, 27 variants, each once), a view opens in the header, footer or note of the first marker at or behind the insertion point in the main text, or of the last marker when none is behind it (at-start, at-between, at-end, mixed-start and others); with text selected its start counts (at-all). The insertion point is at the end of that header or note, or at the start of that footer, wherever it was before (head-mid, head-click, heads-first, headfoot, note-mid).
- Document View puts the insertion point behind the marker of the header, footer or note it was in, also when that is not where it was in the main text before (at-back, start-back, other-back, heads-back). The pages stay scrolled as they were, even if it then does not show (far-back).
- Of thirty notes the one with the insertion point shows: its line comes a quarter of the window down, as far as there is something above and below it, as before typing (many-start, many-mid, many-end, many-new).
- Header/Footer View shows the headers and footers that markers bring in, in the order of their markers, from the top of the text area, on grey:
  - a header: its text on white, as tall as its lines (64 pixels for four empty lines of Geneva 12), a black line, a bar of 19 pixels, three black rows;
  - a footer: a black line, the bar, a black line, its text on white, three black rows;
  - six rows of grey between one and the next.
  The bar holds an icon of a page with its header (or footer) marked and two check boxes, Even and Odd, both checked for a new header or footer: Even from x 114 to 125, Odd from 172 to 183, 3 to 14 pixels below the bar's top. They choose the pages the header is for (spec/printing.md, V6). A click unchecks a box or checks it; unchecking the only one that is checked checks the other, so a header always has its pages (V10 neither, neitherback). Typing goes on where the insertion point was (boxtype). A click on a box is no step for Undo: ⌘Z takes back the step before it, here the footer's text, and the box is again as it was then (boxundo). The text lies as on the page: "Head" in a new header's last line had its baseline 60 below the top.
- On the pages a click on a header, a footer or a note does nothing, and neither does a drag from one into the text (V10, 18 variants, each once but for foottwo; headone, footfrom, notefrom, headdrag). A double click opens the header, footer or note that it hits in its view, also beside its text, with the insertion point where the View menu would put it, not where it was clicked: at the end of the header or note, at the start of the footer (headtwo, headleft, headblank, footword, footlow, footleft, notetwo, noteblank). That is the one under the pointer, not the one next to the insertion point (headother, noteother). The first run of foottwo did not take the two clicks as one, the second did.
- A double click on a note's reference in the text selects the word with the reference; typing over it brings the question about the marker (refdouble).
- Print Preview does not open from the Header/Footer and Footnote views: ⇧⌘P does nothing there (preview, previewnote), as the item is dimmed ([menus.md](menus.md), M5).
- Footnote View shows the footnotes one below the other from the top of the text area, each starting with its number, on white as tall as the notes (18 pixels for one line with its raised number), three black rows below them, grey below that.
- Header and footer markers take no room while hidden: with both after "Line two", the insertion point stood right after "two", and a footnote reference typed next followed "two" as it would without them. Behind spaces that hang over the right margin they hang there too, and make no line of their own (G5 hanging, once). Show Markers (⌘Y) shows each marker as a small icon of a page, 11 pixels apart; the item then reads Hide Markers. The footnote reference then shows as an icon too, raised (V2c, MK1).

## The highlight (V7)

- Selected text shows white on black. In a line the black runs from the first selected character to the last one's right edge, as high as the line.
- When the selection goes on past the line, it runs to the window's right edge, over the margin, and the lines between the first and the last are black from the left edge of the window to the right one; the last line is black from the window's left edge to the selection's end. A selection that ends at the start of a line leaves the left margin of that line black, up to the text (lines, lineend, pasttext, empty, shiftdown).
- A table within the selection shows black beside it and between its lines (T11 all).
- In a cell the same goes within its box, 3 pixels inside its lines (cell, scancell).

## Show Markers (MK1)

MK1 (each of twelve variants once, Geneva 12) made a document with one marker or insert, photographed the window with markers hidden and, after View ▸ Show Markers (⌘Y), shown, then typed "#" and saved the document. A new window starts with markers hidden; the View menu's item then reads Hide Markers.

- While shown, every marker is an icon: a square of 9 by 9 pixels starting a pixel right of where the marker starts, its bottom row the same as the letters' bottom row, and the next character 11 pixels further on. So shown are header and footer markers (a page with its top or bottom band marked), footnote references (raised 4 pixels, as the reference is, in place of its number), the page number field (in place of the number), the date and time fields that Insert Date/Time… makes as Updating Marker (in place of the date or time) and soft hyphens (which take no room while hidden). Each kind has a picture of its own; WriteThen draws its own pictures.
- The icons have no part in where lines end, also after typing with the icons shown: the lines stay as they are with markers hidden, and a line that had room for four points more runs over the right margin with two icons in it (G5 fullshown, fullcut, fullback, once each). Six footnote references change no line either, though an icon is wider than a number of one digit (G5 fullnote, once). In a cell the line stays one too and is cut off 3 pixels before the cell's edge, and the row keeps its height (T23 shown, hidden, twice each).
- The icons of headers, footers and soft hyphens push all behind them 11 pixels on, wherever it stands: a word at a tab stop leaves its stop, and a centred, right-aligned or justified line starts where it did and ends further to the right (G5 icontab, fulljust, fullcentre, fullright, iconhyphen, twice each). Those of footnotes, page numbers, dates and times stand in place of text: a centred line with them is centred with the icons (G5 iconnotes, iconpage, icondate, twice each; MK3).
- A date or time inserted as Fixed Text is plain text and shows no marker. Tabs and paragraph ends show nothing with Show Markers.
- The insertion point stands after the icon, where "#" was then typed (all variants).
- Page breaks, column breaks and Keep on Same Page show no icon: MK2 (each variant once) went back to page 1 after a page or column break and found nothing after "Alpha", and kept paragraphs (one of three, or all three) looked the same with markers shown.
- In Header/Footer View a page number field is always an icon, also with markers hidden, and takes the icon's 11 pixels (MK2: "Page " and Insert Page # in a new header). In Document View the header on the page shows the page's number, and with markers shown the icon, the centred text then a pixel further left (MK3, once); the core lays the header out with the icon's width and matches both icons' places (header and marker) to the pixel.

The core breaks lines as with markers hidden and then places the characters with the icons, and its view gives each marker's icon (`view::Icon`); the six documents with icons match the shots to the pixel, as does where the text after the last icon starts.

## What a document keeps of the View menu (MK9)

Show Markers, Show Invisibles and Hide Graphics are kept in the document: saved with one of them on, closed and opened again, it shows the same (markers, four, graphics, once each). A new window begins without them (window), but for a default document that has them (DD1 view, for the signs; default, for the other two). None of them is a change: a document that was changed by nothing else is not saved for it. WriteNow opened WriteThen's documents with all three (ours), and those in the format of WriteNow 2.2 with the first two (ours22): that has no place for Hide Graphics.

## Show Invisibles (MK2, MK3, MK8)

View ▸ Show Invisibles (⌘;; the item then reads Hide Invisibles) shows spaces, tabs and paragraph ends; it is independent of Show Markers and both can be on. MK2 (once) and MK3 (four variants once each, Geneva 12 and 36) photographed it. Nothing it shows takes room: the text stays where it was. A document keeps that it is on (below).

- A space: a dot of one pixel in the middle of the space (half its width, rounded down, from its start), 3 pixels above the baseline, in 12 and 36 point alike.
- A tab: a bracket open at the top, from 2 pixels after the tab's start to 2 pixels before its end, 3 rows tall with its bottom on the row above the baseline, drawn in 50 % grey (every other pixel). A tab of a pixel showed nothing. A tab with a leader has both, the bracket and its leader (LD1 signs, once).
- A paragraph end: a bent arrow pointing left, 9 pixels wide and 8 tall, its tip a pixel after the paragraph's text and its bottom on the row above the baseline, the same in 36 point. The last paragraph, which has no paragraph mark in the file, shows it too, and an empty paragraph shows it at the line's start.

The core's view gives each sign's place (`view::Invisible`); in the five documents photographed, every sign is where WriteNow drew it.

MK8 (22 variants, once each; above, pages, columns and headtable twice, with the same pixels both times) shows the rest. Rows and columns are the page's, from its corner:

- **Signs elsewhere.** Tables have them in every cell (cells, typed, tabbed), and so do headers, footers and notes, with the tables in them, both in their own view and on the page (pages, headtable, note). A tab that finds no stop and takes the rest of its line has a bracket as long as that, to the line's right margin (tabbed, in a cell). An empty header shows the arrows of its paragraphs, also those above the printer's edge.
- **The printer's edges.** A frame of a pixel, every other one black, along the inside of the area that the printer reaches: rows 31 and 760, columns 30 and 581 on US Letter; on A4, in landscape and at 75 % where the paper's rectangle in the file says (a4, a4land, landscape, reduce75). A page is shown without its binding margins, and the frame lies the left one further to the left: with 36 points there it has no left side, and its right one is column 545. With margins that alternate the other one counts on even pages (bind, alternate).
- **Header and footer.** Over the whole width of the page a line on the header's last row and on the footer's first, every fourth pixel black.
- **Which pixels are black** goes by the place in the document, through all its pages: of the frame those whose row and column make an even sum, of the lines every fourth from column 0 in even rows and from column 2 in odd ones. Rows count from the end of the first page's header (65 points high, and 124 in headtable and headopen), or from the top of the first page where Page Setup sets its height (hfheight, 108 points). That fits 29 photographs; a header with a set height whose text has an odd one was not tried.
- **Text kept on one page.** Over the whole width of the page a row of small v's on the first two rows of the first line, and one of ^'s on the last two rows of the last line. They are 8 pixels apart, with black pixels at 3 and 5 of every 8 columns on the outer row and at 4 on the inner one. Two paragraphs that are each kept by itself have both between them (apart). With columns they are as wide as the column (columns, two of 306).
- **A table** has them too, with the paragraph after it, as those two are always kept together. The v's are inside the first cell, 3 pixels from its lines, and only as wide; the ^'s are on the paragraph's last rows, over the page (cells, typed). A line above the table that is kept has its own two rows, not one with the table (above).
- All of this is drawn by inverting: where a v lies on the frame's dots they are white, and on selected text so are the v's.
- The Header/Footer and Footnote views have the signs alone. Print Preview shows nothing of it (preview), and paper has nothing of it: the PostScript printed with the signs shown is the same, byte for byte, as without them (print).

In the core these lines are the view's `guides`. They are where WriteNow drew them in the 29 photographs compared, and in ten so are all signs in the window, but for those of a selected line, which were not compared. WriteThen draws them in the grey of its signs, below the text, and does not invert.

## Print Preview (V2, V5, V8, V9)

V5 opened a three-page document with a header and footer, chose File ▸ Print Preview (⇧⌘P) and photographed it after each click on the panel's controls (spec/dialogs.md). V8 did the same with twelve numbered pages, and V9 with 5 to 110 pages; every variant ran once. Places are pixels on the 800 by 600 screen, and a page's size is that of its white.

**What shows.** The pages lie on grey left of the scroll bar and the panel, as large as fits. Each has an outline of one pixel and a black shadow three pixels wide along its right and bottom edges.

- It opens at the page with the insertion point (at3), with the view and Facing it was left with (again) and the magnifier; the first time with one page.
- *One page* is 414 by 537 (537/792 of the paper) from 139,33. *Two pages* lie side by side, 330 by 427 from x 13 and 349, y 88.
- *Many pages* shows all of them, up to 60 at least, each with its number in a white box 11 pixels high below its shadow (11 wide, 17 with two digits). 110 pages do not fit: seven rows of 15 show, and the rest is scrolled to.
- *Facing* shows spreads: page 1 alone on the right half of the first, 2 and 3 on the second, and so on. The halves share a line, and an empty half, before page 1 or after the last page, is outlined with dashes. The Views' icons change to spreads. One page then means one spread, without numbers: 333 by 430 each from x 13 and 347, y 86. Two pages means two spreads below each other, with numbers: 195 by 252 from x 151 and 347 (194 wide), y 34 and 304.
- Another view or Facing keeps the first page shown: the row it is on comes first. From page 2 two pages show 1 and 2, from 11 and 12 one page shows 11, and from 5 and 6 Facing shows the spreads 4–5 and 6–7 (turn, two, facing).

| Pages | Across and down | Page | First at | Next |
|---|---|---|---|---|
| 3 | 3 × 1 | 218 × 282 | 13,154 | 224 |
| 5 | 3 × 2 | 194 × 252 | 31,34 | 218, 270 |
| 7 | 4 × 2 | 162 × 209 | 13,62 | 168, 256 |
| 12 | 4 × 3 | 125 × 162 | 42,34 | 161, 180 |
| 20 | 5 × 4 | 89 × 116 | 46,36 | 128, 134 |
| 30 | 6 × 5 | 68 × 89 | 47,34 | 106, 108 |
| 50 | 9 × 6 | 54 × 71 | 27,34 | 73, 90 |
| 60 | 10 × 6 | 54 × 71 | 22,34 | 66, 90 |
| 110 | 15 × 7 | 38 × 49 | 19,42 | 44, 76 |

| Pages, Facing | Spreads | Spread | First at | Next |
|---|---|---|---|---|
| 3 | 1 × 2 | 390 × 252 | 151,34 | 270 |
| 5, 7 | 2 × 2 | 330 × 212 | 13,60 | 336, 258 |
| 12 | 3 × 3 | 218 × 140 | 13,51 | 224, 174 |
| 20 | 3 × 4 | 180 × 116 | 41,36 | 215, 134 |
| 30 | 4 × 4 | 161 × 104 | 13,45 | 168, 132 |
| 50 | 5 × 6 | 110 × 71 | 29,34 | 131, 90 |
| 60 | 5 × 7 | 90 × 58 | 45,38 | 128, 76 |
| 110 | 7 × 7 | 90 × 58 | 13,38 | 96, 76 |

These are not always the largest pages that would fit: 50 pages in 10 × 5 would be 78 high instead of 71. A rule that gives every grid measured: the fewest rows that hold all pages at the height those rows leave, in as few columns as that takes, but a row less if the pages come out at least 14 pixels taller for it (15 did, 12 did not).

**Scrolling** goes by rows of pages: an arrow of the scroll bar, a click in its grey area, Page Up and Page Down one row, Home to the first and End to the last. Two pages thus turn two at a time, two spreads one spread at a time. The four arrow keys do nothing. The scroll bar is off when everything shows.

**The tools.**

- *Magnifier.* A click on a page, in any view, shows that page at full size with the place clicked in the middle of the window's height, as far as the page goes: 8 pixels of grey stay above and below it (its top at 38 at most, its bottom at 566 at least). It is centred across, from x 40. The magnifier now shows a minus and Views and Facing are dimmed. Another click goes back to the same view and row. A click on the grey does nothing.
- *Hand.* Dimmed while the pages are reduced. At full size it drags the page as far as the mouse goes, within the same limits; sideways nothing moves, since the page fits. The scroll bar's arrows move 8 pixels here; Page Down and Page Up went from one end to the other (263 pixels), and Home and End go there.
- *The third tool.* A click on a page leaves the preview with that page's top at the top of the document's window. The insertion point stays where it was: typing goes back to it (place, gomany, gotwo).

**Leaving.** Done, Return and Command-period (V2) go back to the window as it was. Print leaves the preview and opens the Print dialog over the document; Command-period there cancels that.

The core's `preview` module places the pages for a room of any size. On the lab's screen one and two pages, Facing with one and two, and the grids of 3 pages come out to the pixel, the others within two pixels, and seven rows of spreads within four. The FFI's `wt_preview_json` gives a shell the rectangles to draw `wt_print_json`'s pages into. WriteThen's own shells also turn a row with the arrow keys and the scroll wheel.

## Columns

With two or three columns (P12, once each) the window shows a page's columns side by side, each its column's width (306 or 204 pixels) right of the one before, and each column's window placed as a page's is: the second column's first line, 7 points above its grid line, lay at 82 below the page's top, the third's at 75. On screen the columns are not spread to one height as on paper. After a column break the grid starts afresh, so the columns beside it start at the same height; with a note on the tenth line the second column starts 3 pixels higher than the first, as its first line does above the grid line (P18 coltwo, colpage, note).

## Style pop-ups (ST1, ST2, ST11)

A document with a style of its own, beyond the seven of a new document, shows two pop-up menus at the bottom of its window, where the horizontal scroll bar starts, which grows shorter: the paragraph style of the paragraph with the insertion point (with its name, for example "Paragraph Style-1" or "Table Style") and to its right the character style of the first selected character, empty for none (CS1: "Character Style-1" with the insertion point in such text; empty with a selection that started in text without one). They appeared as soon as New… had made a style, and in a saved document with a style made by New… when it was opened again (ST2). Documents with only WriteNow's own styles never showed them, also with Header, Footnote or Table Style chosen (ST1, eight documents). The left end of the bar lay under the system's Control Strip in the lab, so where the pop-ups start is not yet measured; on the 800 by 600 screen the bar runs from y 581 to 596, the paragraph pop-up ends at x 332 with its arrow (11 pixels wide) centred at 324, and the character pop-up ends at 519, its arrow centred at 510, where the scroll bar's left arrow begins (ST1b).

Held open (ST11, once each), the first lists New Paragraph Style… with ⇧⌘Y, Remove with the signs of a ruler and a letter, and below a line the paragraph styles, set in under the style they are based on as in the Custom menu's submenu, the one shown checked; the second New Character Style…, Remove with the sign of a letter, and below a line No Character Style in italics and the character styles. They open upwards, their last item just above the bar. Choosing a style applied it as the submenu's item does: the paragraph with the insertion point got the style and was selected, its characters without a style of their own went along, and the character pop-up became empty with it; a double-clicked word got the character style.

## Where a document opens

A new document, and one opened with the default header, footer and factor, shows its first line at screen y 64: the window is scrolled 85 pixels down the first page. With the first line closer to the page's top the window is scrolled less, in steps of 16: 69 with a factor of 6 (first line at 71), 53 with header and footer of 30 (first line at 54). Leaving the active ruler scrolls the window to the top of the page (spec/editing.md), which puts the first line at 149.

A document that was saved opens with its window as it was then (WP1, 17 variants, each once):

- as far down the pages (middle, range), also when that is not where the insertion point is (away, above);
- with the insertion point there (middle), or the same text selected, so that typing replaces it (word, range), in a table's cell too (cell);
- in Header/Footer View or Footnote View, with the insertion point in that header or note (header, note). Document View then shows the main text as far down as it was;
- in a window of the same size at the same place on the screen (window);
- at the end of the document if the place lies beyond it (far, far2), at the top of the first page for one above it (minus, zero).

Scrolling alone changes nothing in the file, and closing does not ask: a document that was scrolled back to the start after it was saved opened where it had been saved (later). WriteNow does not notice a selection that the file puts past the end of its text or in no text at all (past, lost; made by hand): it opens the document, and what is typed then goes nowhere.

Beyond 65535 points, from the 82nd page on, WriteNow opens a document in the right place too, but the next character typed there makes the window jump to a place 65536 points higher up; the text goes where it should (deep, deeper: 8000 lines). WriteThen stays with the insertion point.

A document of WriteNow 2.2 opens as far down as it was, with the insertion point at the start of the text (O2).

WriteThen does the same, but for the window's size and place, which the applications keep by themselves: WriteNow's documents were saved for screens of 512 or 640 points. With a selection that is nowhere the insertion point is at the start.

The core's `screen` module places lines and pages this way, and its session maps the lab's clicks through it: all keyboard, mouse and editing logs still replay to WriteNow's documents.

## The documents' windows (CW1)

Each variant once, with one to five new documents on a screen of 800 by 600, each opened in front of those before it. View ▸ Clean Up Windows… shows a row of five pictures; a click on one arranges the windows at once, the one in front first and the others in their order from front to back (order). Together they take 740 pixels of the screen's width, which leaves the disks and the Trash in sight, and what is below the ruler of its height.

1. On one place, as wide as the paper (630 with the scroll bar), each window's title 10 pixels below the one behind it; all end at the bottom of the screen. That is also how new windows open.
2. On one place, all the same.
3. Above each other, as wide as the paper, each its share of the height.
4. Beside each other, each its share of the width and as high as the screen; one alone is no wider than the paper.
5. As small as a window goes, 184 by 137 pixels, in rows of four.

No window gets smaller than that: with five in the third or fourth arrangement four have a place of their own, and the last is behind the first, which is 10 pixels lower to show its title (five).

View ▸ Send Window Behind (⌘=) puts the front window behind all others, where it is, and the next one is in front; after three times with three windows the first is back (behind). With one window it is dimmed (single). The View menu lists the windows in the order they were made, whichever is in front.

WriteThen: the applications have all three, with a larger smallest size and whole titles in sight, on the Mac in the Window menu. Wayland lets no program place its windows: there the two commands are dimmed.

## Scrolling (K4, K5)

K5 (each of its variants once, 283 pictures) opened K4's document of 80 numbered lines, each 16 pixels high, pressed keys, clicked and used the scroll bar, and photographed the window after each step; three variants typed lines in a new document. K4 (spec/keyboard.md) saved where the insertion point went. The window is 521 pixels high, from screen y 60 to 581. In what follows a place in the window is counted from its top.

**Keys and the scroll bar.** They move the window and leave the insertion point where it was, also when it no longer shows.

| Action | Window |
|---|---|
| Page Down, Page Up; a click in the scroll bar's grey area | 501 pixels on or back: its height less 20 |
| The scroll bar's arrows | 16 pixels |
| Home | to the top of the first page |
| End | to the end: the last page's bottom edge and the band below it at the window's bottom |
| Go to Page… (⇧⌘G) | the page's top edge to the window's top |
| Go to Selection | as before typing (below), for the insertion point or the start of the selection |

The window never moves beyond the top of the first page or the end. Go to Page… proposes the number after that of the page at the window's top; the insertion point stays (K5 goto, gotoself). It goes by the numbers on paper: with Starting Page Number 5, 6 went to the second page, 2 to the first, and on the second page it proposed 7 (V10 goto6, goto2, gotoshown). A drag of the scroll box over 100 pixels moved the window from 85 to 480 in this two-page document (thumb).

**Showing the insertion point.**

- *The arrows, with and without Shift, and clicks* move the window by as little as shows the whole line the insertion point is now on (lines, downs, ups, shiftd, part, parttop).
- *Before typing, and after everything else that changes the text or its look* (paste, cut, a style, a word found), the line of the insertion point is looked up. If all of it shows, the window stays. If it lies above, or its top is cut off, it comes a quarter of the window down: its top at 130. If it lies below, its bottom comes there (back, find, bold, paste, cutb, cutt).
- After ⌘↓ the line at the window's bottom counts as lying above: the next thing typed brings its top to 130, even though it shows whole (typing, flush, whole). A click makes it an ordinary line again.
- *While typing and deleting* the line of the insertion point keeps its place in the window. When text grows downwards the insertion point may sink until its line starts a third of the window down, at 173; from there on the text moves up instead. This holds for Return, for a line that wraps and for Backspace into the line before (typing, middle, wrap, backup, fresh, words).
- *In lines of 27 pixels or more* the window does not move while the line that typing or deleting brings the insertion point to shows whole: it may sink to the window's bottom, and then stays there, the text moving up a line at a time. K8 typed 24 lines in heights from 18 to 61 pixels, in larger type and with line spacing, Flexible and Fixed (22 variants, each once, a picture after every second line; three of them delete, or type in the middle): lines of 26 stopped at a third, those of 27 did not. What counts is the height of the new line, not how far the insertion point moves (down24, down12). When the new line ends 0 or 3 pixels above the window's bottom, it counts as after ⌘↓: the next thing typed brings its top to a quarter of the window, as far as the pages go (x27, x33); with 5 pixels it does not (x61).
- ⌘↑ and ⌘↓ are in spec/keyboard.md. ⌘A shows the start of the text in the same way as Go to Selection: with that in the window it stays (all), with the window on the second page it goes to the top of the first (PA1 break-all).
- Undo puts the window back where it was at the step it undoes, and Redo where it was when Undo was chosen (undo, undostay, redo).

The core does all of this (`core/src/session/window.rs`); a shell passes on the keys and what its scroll bar does, and draws the view at the scroll the core gives. Replaying K5's logs puts every numbered line of the 283 pictures where WriteNow drew it, typing what K8 did puts every line of its 267 there, and K4's 36 logs give the text WriteNow saved.

## For a screen reader

This is WriteThen's own; WriteNow has nothing of the kind, and nothing here was measured.

WriteThen draws the text, and a drawing says nothing to a screen reader. So the core gives a shell the text beside it (`wt_reading_json`, `core/src/session/reader.rs`), and the shell puts that where the system looks for text:

- In the main text it is the page with the insertion point; in a header, a footer, a footnote or a cell, the hundred lines round it. Reading aloud ends where the text does. So where the system says that somebody listens, as the Mac and Windows do, it is twenty pages at a time (`wt_set_reads`): most of an hour. Not all of a long text, and not for everybody, as it is worked out after each key.
- Every line drawn is a line of it, so that a reader that goes by lines says what stands on the screen. A line that Return did not end has a line break there all the same, but not on the Mac, where VoiceOver would stop in the middle of a sentence: there the view tells where the lines are.
- A note's number, a page number, a date and a time are the text they show. What has no text is a name in brackets: `[picture]`, `[footnote 2]`, `[table of 2 rows and 3 columns]`. A table's text comes when the insertion point is in the cell.
- With it come the selection and the end of it that moves, and the place: "Page 2", "Footnote 1", "Table, row 1, column 2". The place is said when it changes.
- The other way round, what the reader or a braille display selects there is selected in the document (`wt_read_at`), and text that a voice or a correcting keyboard changes there is typed over in the document.
- Where a part of that text shows is known too, and which character is at a point (`wt_read_rect_json`, `wt_read_point`). The Mac asks for it, for the frame round what is read.
- On the Mac the accents in the list of a held key, input methods and dictation count in the same text. They type in the place of a part of it (`wt_type_over`): the letter whose key was held gives way to its accent, and Undo takes both with the rest of the word.

On the web page and in the Linux application this is the field that has the keyboard, which stands at the insertion point; on the Mac it is the view that draws the text. After a command it is said how letters look now, if that has changed ("Bold on", "14 point"). F6, or ⇧F6 the other way, goes to the next part of the window: ruler, the way back from the notes (docs/deviations.md), table tools, styles, panels. Tab goes through a part and Escape back to the text; from the text it closes the panels that leave the keyboard there. A press with the mouse on what is no control, such as the desk or a scroll bar, leaves the keyboard to the text. On the ruler the arrows move a margin or a tab by the step of a drag, with Option by a point; Delete takes a tab away, and Return on a tab's well adds one on the next whole number. Undo and Redo are the document's there and in the menus as in the text, and a field's own in a field with text in it. F10 goes to the menus, and in the application for Windows Alt too, with a letter to the menu that begins with it. Where a style has one of these keys, Option goes with it. What Find finds is said, as the keyboard stays in its panel.

On the Mac the menus are macOS's (⌃F2), and ⌃Tab in the text does what F6 does, as it leaves any text there that has a use for the Tab key itself. Who comes to the ruler that way can use Tab for all that is on it, also with "Keyboard navigation" switched off in macOS's settings. A margin's marker and a tab are sliders with their place in the ruler's numbers as the value, which a screen reader can move too; a tab can be deleted. The colours, the table formats and the pages of Print Preview, which are drawn, are found one by one, and so are the boxes for even and odd pages on a header's bar.

What was looked at is what a screen reader asks for: Chromium's accessibility tree on the page, and AT-SPI in the Linux application, where a selection set from outside was tried too. The Mac's self-test asks the views the same way: it goes through all windows, panels and dialogs in both looks for something that can be clicked and has no name, and measures how much the words on them stand out, also in dark mode.

The Linux application was also tried with a screen reader itself: Orca 50.3 without its voice, on a screen of its own, by what its log says that it speaks. Text by letters, words and lines, selecting, tables from cell to cell, notes and headers, menus, ruler, dialogs, panels and Print Preview are all spoken. WebKitGTK (2.52) leaves Orca without some of it, and the page and the application do that themselves (`mute` in `web/page/host.js`):

- What changes in an element that is to be read out when it does (`role=status`, `aria-live`) is told to nobody. The application announces it.
- Of a field with another value WebKitGTK says that all of it is gone and all of it has come, and Orca reads the page from beginning to end after a Return. So a small change is made in the field as typing would make it, and another page's text comes while the field is not there, which is silent; then the place is said, and the line.
- After a dialog of GTK's, such as Open…, it does not say what has the keyboard.
- ⇧Tab has no name there, and ⇧Ctrl+U begins the number of a character in GTK before the page sees it. In WriteThen they are the cell before and Page Setup….

⌘A is silent with the insertion point at the end of the text: Orca takes the selection for one that comes of typing.

The Windows application was tried with NVDA 2026.3.3 on Windows Server 2025, also without its voice and by its log: four runs, with 24 starts of the application as it was and 24 as it is now. It speaks what Orca does, and Windows' own dialogs. For NVDA the application does this:

- In 13 of the 24 starts NVDA did not get into WebView2's process in time. It read by way of UI Automation then, one key behind: after Down the line that was left, after Right the letter before. It goes on so until the keyboard comes to the page anew. So the application takes the keyboard from its page for a moment, 0.7 seconds after that is there, if Windows says that something reads the screen; then all 24 starts were right.
- To NVDA a page is a text to go through with keys of its own. After an Escape in the text the letters typed were such keys, and were lost. The application's page is a program to it (`role=application`), and gets Escape and the letters itself.
- NVDA tells how letters look by the field's own font. The field has that of the insertion point, its size, style and alignment.

The Mac application was tried with VoiceOver on macOS 15 and 26, by the words that it says: nine runs, with TextEdit beside it to compare with. What the application does for it:

- VoiceOver gives the keyboard to each window that comes. The table's tools and Check Spelling, which leave it to the text, do not take it then, but for F6 and the mouse.
- It says what is at the insertion point for each thing that it is told of, and breaks the first off for the second. So it is told only of what has changed: the text, the selection, or both.
- Of another text it says nothing by itself. The line in it is said with the place: "Page 2, The garden in summer". While VoiceOver reads on by itself nothing is said, as that would end it.
- What the first start asks, and what is told after a crash, is said two seconds after the window has come. VoiceOver begins with the button that has the keyboard, and drops what it was told before that.
- It takes a text for one to type in only if its value can be set from outside.

Open, everywhere: after Go to Page the line of the insertion point is read, which stays where it was. The number at the head of a note is read with its first word, as "1A note". With NVDA: in dialogs it keeps to keys of its own, so that the arrows do not go through the table formats. With VoiceOver: a page in Print Preview says nothing when it is pressed. With Orca and in a browser reading aloud ends with the page, and the arrows go on to the next: neither tells the page that somebody listens. Narrator, JAWS and braille were not tried.

## Left out

- After ⌘D from a header that a pasted table had made taller, WriteNow's window stood 15 pixels higher on the pages than WriteThen's: scrolled by 70, not 85 (PA1 table-head, once). What it goes by is not found; the same lines show.
- The exact pixels of the icon on a header's or footer's bar: it is WriteNow's artwork. WriteThen writes "Header" or "Footer" there.
- How the scroll box's place follows from the document's length, and scrolling sideways: the system's scroll bars do both their own way.
- Of Print Preview: whether each window remembers its own view and Facing, the grid for other numbers of pages than those measured and on other paper, how many pages fit before it scrolls (between 60 and 110), and how far a page at full size moves in a window half its height. A preview changes nothing in a document, and WriteThen's shows every page in all these cases.
