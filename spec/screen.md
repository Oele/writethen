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

The second page's first line lies higher than the first page's by as much as it starts above the grid line of P1 to P9 (spec/printing.md): with a 631-point window, the 40th line starts at 624 in the column, 7 above the grid line at 631, and lies at 89 − 7 = 82. Every row of the table fits this: the column is cut into the windows of the printed pages, and each window is shown from the header and the factor below its page's top, the lines that start a little above it included. The rest of a page below its window is the footer and 7 points. How footnotes show on screen is not yet observed.

Go to Page… with 2 scrolls the window so that the second page's top edge lies at the top of the text area, the band just above it. Six clicks on the up arrow then showed the band at screen y 146 to 155 in every variant: each click scrolls 16 pixels.

## Columns

With two or three columns (P12, once each) the window shows a page's columns side by side, each its column's width (306 or 204 pixels) right of the one before, and each column's window placed as a page's is: the second column's first line, 7 points above its grid line, lay at 82 below the page's top, the third's at 75. On screen the columns are not spread to one height as on paper.

## Where a document opens

A new document, and one opened with the default header, footer and factor, shows its first line at screen y 64: the window is scrolled 85 pixels down the first page. With the first line closer to the page's top the window is scrolled less, in steps of 16: 69 with a factor of 6 (first line at 71), 53 with header and footer of 30 (first line at 54). Leaving the active ruler scrolls the window to the top of the page (spec/editing.md), which puts the first line at 149.

The core's `screen` module places lines and pages this way, and its session maps the lab's clicks through it: all keyboard, mouse and editing logs still replay to WriteNow's documents.

## Open questions

- Footnotes, headers and footers on screen; the Header/Footer and Footnote views.
- How far the window scrolls when typing reaches its bottom, and with the scroll bar's grey area.
- Print Preview's page images.
