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
  The bar holds an icon of a page with its header (or footer) marked and two check boxes, Even and Odd, both checked for a new header or footer. The text lies as on the page: "Head" in a new header's last line had its baseline 60 below the top.
- Footnote View shows the footnotes one below the other from the top of the text area, each starting with its number, on white as tall as the notes (18 pixels for one line with its raised number), three black rows below them, grey below that.
- Show Markers (⌘Y) shows each header and footer marker in the text as a small icon of a page; the item then reads Hide Markers. A footnote reference shows its number either way.

Print Preview (⇧⌘P, V2) shows the first page reduced to 414 by 537 pixels (about 68 percent), from x 139 and y 33, on grey; the panel of spec/dialogs.md is at the right. Command-period goes back to the window as it was.

## Columns

With two or three columns (P12, once each) the window shows a page's columns side by side, each its column's width (306 or 204 pixels) right of the one before, and each column's window placed as a page's is: the second column's first line, 7 points above its grid line, lay at 82 below the page's top, the third's at 75. On screen the columns are not spread to one height as on paper.

## Where a document opens

A new document, and one opened with the default header, footer and factor, shows its first line at screen y 64: the window is scrolled 85 pixels down the first page. With the first line closer to the page's top the window is scrolled less, in steps of 16: 69 with a factor of 6 (first line at 71), 53 with header and footer of 30 (first line at 54). Leaving the active ruler scrolls the window to the top of the page (spec/editing.md), which puts the first line at 149.

The core's `screen` module places lines and pages this way, and its session maps the lab's clicks through it: all keyboard, mouse and editing logs still replay to WriteNow's documents.

## Open questions

- Clicking into headers, footers and footnotes on the pages; what the Even and Odd check boxes do; the icon's exact pixels; several notes and long notes in Footnote View.
- How far the window scrolls when typing reaches its bottom, and with the scroll bar's grey area.
- Print Preview's page images.
