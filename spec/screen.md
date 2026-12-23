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

The core's page view adds these to the session's view as decorations: lines that cannot be clicked into yet, and the rules.

## Views (V2, V2c, V2d)

V2 (each variant once) opened a document with a header and footer and one with a footnote and used the View menu; V2c (once) made a header, a footer and a footnote in a new document with the Format menu's Insert New Header (⇧⌘H), Insert New Footer (⇧⌘F) and Insert New Footnote (⇧⌘N) and photographed the window and the View menu after each step; V2d (each once) saved such documents.

- The View menu begins with Document View (⌘D), Header/Footer View and Footnote View, the current one checked.
- Header/Footer View is enabled when the main text has a header or footer marker: not in a new document, and not in V2's documents, whose header and footer were the default ones that a new document already has (spec/file-format.md), which no marker brings in. Footnote View is enabled when the document has a footnote.
- Insert New Header switches to Header/Footer View with the insertion point in the new header's last paragraph; Insert New Footer, with the insertion point in the new footer's first paragraph; Insert New Footnote switches to Footnote View with the insertion point after the note's number. Document View brings the pages back, scrolled as they were.
- Header/Footer View shows the headers and footers that markers bring in, in the order of their markers, from the top of the text area, on grey:
  - a header: its text on white, as tall as its lines (64 pixels for four empty lines of Geneva 12), a black line, a bar of 19 pixels, three black rows;
  - a footer: a black line, the bar, a black line, its text on white, three black rows;
  - six rows of grey between one and the next.
  The bar holds an icon of a page with its header (or footer) marked and two check boxes, Even and Odd, both checked for a new header or footer: Even from x 114 to 125, Odd from 172 to 183, 3 to 14 pixels below the bar's top. They choose the pages the header is for (spec/printing.md, V6). The text lies as on the page: "Head" in a new header's last line had its baseline 60 below the top.
- Footnote View shows the footnotes one below the other from the top of the text area, each starting with its number, on white as tall as the notes (18 pixels for one line with its raised number), three black rows below them, grey below that.
- Header and footer markers take no room while hidden: with both after "Line two", the insertion point stood right after "two", and a footnote reference typed next followed "two" as it would without them. Show Markers (⌘Y) shows each marker as a small icon of a page, 11 pixels apart; the item then reads Hide Markers. The footnote reference then shows as an icon too, raised (V2c, MK1).

## The highlight (V7)

- Selected text shows white on black. In a line the black runs from the first selected character to the last one's right edge, as high as the line.
- When the selection goes on past the line, it runs to the window's right edge, over the margin, and the lines between the first and the last are black from the left edge of the window to the right one; the last line is black from the window's left edge to the selection's end. A selection that ends at the start of a line leaves the left margin of that line black, up to the text (lines, lineend, pasttext, empty, shiftdown).
- A table within the selection shows black beside it and between its lines (T11 all).
- In a cell the same goes within its box, 3 pixels inside its lines (cell, scancell).

## Show Markers (MK1)

MK1 (each of twelve variants once, Geneva 12) made a document with one marker or insert, photographed the window with markers hidden and, after View ▸ Show Markers (⌘Y), shown, then typed "#" and saved the document. A new window starts with markers hidden; the View menu's item then reads Hide Markers.

- While shown, every marker is an icon: a square of 9 by 9 pixels starting a pixel right of where the marker starts, its bottom row the same as the letters' bottom row, and the next character 11 pixels further on. So shown are header and footer markers (a page with its top or bottom band marked), footnote references (raised 4 pixels, as the reference is, in place of its number), the page number field (in place of the number), the date and time fields that Insert Date/Time… makes as Updating Marker (in place of the date or time) and soft hyphens (which take no room while hidden). Each kind has a picture of its own; WriteThen draws its own pictures.
- A date or time inserted as Fixed Text is plain text and shows no marker. Tabs and paragraph ends show nothing with Show Markers.
- The insertion point stands after the icon, where "#" was then typed (all variants).
- Page breaks, column breaks and Keep on Same Page show no icon: MK2 (each variant once) went back to page 1 after a page or column break and found nothing after "Alpha", and kept paragraphs (one of three, or all three) looked the same with markers shown.
- In Header/Footer View a page number field is always an icon, also with markers hidden, and takes the icon's 11 pixels (MK2: "Page " and Insert Page # in a new header). In Document View the header on the page shows the page's number, and with markers shown the icon, the centred text then a pixel further left (MK3, once); the core lays the header out with the icon's width and matches both icons' places (header and marker) to the pixel.

## Show Invisibles (MK2, MK3)

View ▸ Show Invisibles (⌘;; the item then reads Hide Invisibles) shows spaces, tabs and paragraph ends; it is independent of Show Markers and both can be on. MK2 (once) and MK3 (four variants once each, Geneva 12 and 36) photographed it. Nothing it shows takes room: the text stays where it was.

- A space: a dot of one pixel in the middle of the space (half its width, rounded down, from its start), 3 pixels above the baseline, in 12 and 36 point alike.
- A tab: a bracket open at the top, from 2 pixels after the tab's start to 2 pixels before its end, 3 rows tall with its bottom on the row above the baseline, drawn in 50 % grey (every other pixel). A tab of a pixel showed nothing.
- A paragraph end: a bent arrow pointing left, 9 pixels wide and 8 tall, its tip a pixel after the paragraph's text and its bottom on the row above the baseline, the same in 36 point. The last paragraph, which has no paragraph mark in the file, shows it too, and an empty paragraph shows it at the line's start.

The core's view gives each sign's place (`view::Invisible`); in the five documents photographed, every sign is where WriteNow drew it.

The core lays text out with markers 11 pixels wide while they show, and its view gives each marker's icon (`view::Icon`); the six documents with icons match the shots to the pixel, as does where the text after the last icon starts.

## Print Preview (V2, V5)

V5 (once) opened a three-page document with a header and footer, chose File ▸ Print Preview (⇧⌘P) and photographed it after each click on the panel's controls (spec/dialogs.md).

- The pages lie on grey in an area 692 pixels wide from the screen's left edge and 563 tall from y 20, left of the scroll bar and the panel. They keep 13 pixels from the area's edges and 6 from each other, are reduced as far as the tighter of height and width needs (rounded down to whole pixels) and are centred. Each casts a black shadow three pixels wide along its right and bottom edges.
- It opens with one page, the first: 414 by 537 pixels (537/792 of the paper) from x 139, y 33. The Views' second icon shows two pages side by side, 330 by 427 from x 13 and 349, y 88; the third shows all three pages in a row, 218 by 282 from x 13, 237 and 461, y 154, each with its number in a white box 11 pixels square below its shadow.
- Facing, with the many-pages view, put the first page alone on the right and the second and third side by side below it, as a spread; with one page, the first page on the right half of a spread.
- A click on the page with the magnifier, the tool chosen at first, shows it at full size, centred across (from x 40) with its top at y 38; the magnifier then shows a minus and the Views' icons are dimmed. Another click goes back to the reduced page. The hand is dimmed while the page is reduced.
- Command-period goes back to the window as it was (V2).

The core's `preview` module places the pages this way, and the FFI's `wt_preview_json` gives a shell the rectangles to draw `wt_print_json`'s pages into.

## Columns

With two or three columns (P12, once each) the window shows a page's columns side by side, each its column's width (306 or 204 pixels) right of the one before, and each column's window placed as a page's is: the second column's first line, 7 points above its grid line, lay at 82 below the page's top, the third's at 75. On screen the columns are not spread to one height as on paper.

## Style pop-ups (ST1, ST2)

A document with a style of its own, beyond the seven of a new document, shows two pop-up menus at the bottom of its window, where the horizontal scroll bar starts, which grows shorter: the paragraph style of the paragraph with the insertion point (with its name, for example "Paragraph Style-1" or "Table Style") and to its right the character style of the first selected character, empty for none (CS1: "Character Style-1" with the insertion point in such text; empty with a selection that started in text without one). They appeared as soon as New… had made a style, and in a saved document with a style made by New… when it was opened again (ST2). Documents with only WriteNow's own styles never showed them, also with Header, Footnote or Table Style chosen (ST1, eight documents). The left end of the bar lay under the system's Control Strip in the lab, so where the pop-ups start is not yet measured; on the 800 by 600 screen the bar runs from y 581 to 596, the paragraph pop-up ends at x 332 with its arrow (11 pixels wide) centred at 324, and the character pop-up ends at 519, its arrow centred at 510, where the scroll bar's left arrow begins (ST1b).

## Where a document opens

A new document, and one opened with the default header, footer and factor, shows its first line at screen y 64: the window is scrolled 85 pixels down the first page. With the first line closer to the page's top the window is scrolled less, in steps of 16: 69 with a factor of 6 (first line at 71), 53 with header and footer of 30 (first line at 54). Leaving the active ruler scrolls the window to the top of the page (spec/editing.md), which puts the first line at 149.

The core's `screen` module places lines and pages this way, and its session maps the lab's clicks through it: all keyboard, mouse and editing logs still replay to WriteNow's documents.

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

The window never moves beyond the top of the first page or the end. Go to Page… proposes the number after that of the page at the window's top; the insertion point stays (K5 goto, gotoself). A drag of the scroll box over 100 pixels moved the window from 85 to 480 in this two-page document (thumb).

**Showing the insertion point.**

- *The arrows, with and without Shift, and clicks* move the window by as little as shows the whole line the insertion point is now on (lines, downs, ups, shiftd, part, parttop).
- *Before typing, and after everything else that changes the text or its look* (paste, cut, a style, a word found), the line of the insertion point is looked up. If all of it shows, the window stays. If it lies above, or its top is cut off, it comes a quarter of the window down: its top at 130. If it lies below, its bottom comes there (back, find, bold, paste, cutb, cutt).
- After ⌘↓ the line at the window's bottom counts as lying above: the next thing typed brings its top to 130, even though it shows whole (typing, flush, whole). A click makes it an ordinary line again.
- *While typing and deleting* the line of the insertion point keeps its place in the window. When text grows downwards the insertion point may sink until its line starts a third of the window down, at 173; from there on the text moves up instead. This holds for Return, for a line that wraps and for Backspace into the line before (typing, middle, wrap, backup, fresh, words).
- ⌘↑ and ⌘↓ are in spec/keyboard.md. ⌘A does not move the window (all).
- Undo puts the window back where it was at the step it undoes, and Redo where it was when Undo was chosen (undo, undostay, redo).

The core does all of this (`core/src/session/window.rs`); a shell passes on the keys and what its scroll bar does, and draws the view at the scroll the core gives. Replaying K5's logs puts every numbered line of the 283 pictures where WriteNow drew it, and K4's 36 logs give the text WriteNow saved.

## Open questions

- Clicking into headers, footers and footnotes on the pages; what the Even and Odd check boxes do; the icon's exact pixels; several notes and long notes in Footnote View.
- How the scroll box's place follows from the document's length; scrolling sideways; whether Go to Page… counts pages or uses the numbers printed on them.
- Print Preview: the third tool, the scroll bar, Done, more pages in the many-pages view.
