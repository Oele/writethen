# Printing

What WriteNow 4.0.2 sends to the printer, seen in what LaserWriter 8 (8.3.4) writes when the Print dialog's Destination is File: a PostScript job, ASCII, Level 1 compatible, US Letter, Page Setup at its defaults. In the lab no printer is on the network, so the driver ends with an alert that the document "can not be printed at the current time"; its default button, Print Later, writes the file (harness/README.md).

## Lines on paper are the lines on screen (P2)

Experiment P2 (run once) printed four new documents: one line of Geneva 12, a paragraph of Geneva 12 (seven lines), the same paragraph in Times 12 (five lines) and sixty one-line paragraphs "Line 01" to "Line 60" in Geneva 12 (two pages). The core's test `lab_printed_lines_p2` compares the PostScript with our layout:

- Every line is drawn by itself: a move to the start of its baseline, then its text without the spaces it ends with. The lines are those of the screen layout, broken at the same places (all four documents).
- Lines start at the left margin, 72 points from the paper's left edge.
- Within a page the baselines lie exactly as far apart as on screen, in points for pixels: 16 points for Geneva 12 and Times 12 with the new document's line spacing.
- Before a page's lines, WriteNow sets a clip rectangle from the top of the page's first line, as wide as the imageable area and as high as the lines plus one point.

So WriteNow prints its screen layout at 72 points per inch: the text is placed by the screen fonts' widths, not by the printer fonts'.

The driver makes each line as long as it was on screen. LaserWriter 8 substitutes Helvetica for Geneva, scaled by 1.04, and adds space to every character and ten times as much to every space until the line, from its first character to its last, is as wide as on screen (seven Geneva lines and the one-line document, to about 0.1 point). Times, a printer font itself, only gets a small space per character, negative in all five lines (the screen font is narrower). This is the driver's doing, not WriteNow's, but a re-creation that prints with outline fonts has the same choice: keep the screen's line breaks and stretch, or lay out with the printer's widths and break differently.

## Pages

Experiments P1 and P3 print documents of N one-line paragraphs ("Line 001" …) in Geneva at 9 to 36 point, and long paragraphs of wrapping text, with the default page (US Letter, 65-point header and footer, nothing in them). P3 ran each of 23 documents once, P1 four; with P2's four, 31 printouts. The PostScript gives each page's lines and a clip rectangle that starts at the top of the page's first line. The core's `paginate` tests reproduce every page of all 31: its lines and the top of its text.

Thirty-nine lines of 16 points fill the first page, and so does a single page of any shorter text: its top lies 80 points below the paper's top whatever its length (1 to 39 lines). From the second page on, the pages hold 39 and 40 lines in turn, never 41:

| Lines of 16 points | Pages: lines (top of the text in points from the paper's top) |
|---|---|
| 1 to 39 | 39 or fewer (80) |
| 40 to 78 | 39 (84), the rest (77) |
| 79 to 100 | 39 (84), 39 (84), the rest (73) |
| 1000 | 39 (84), 39 (84), 40 (76), 39 (84), 40 (76), … 26 pages, the last 15 lines (73) |

A model that fits all of them:

- **Where pages break.** The main text is one long column, and the breaks lie on a fixed grid in it, 631 points apart. A line goes on the page whose stretch of the grid holds its bottom; a line that crosses a grid line starts the next page. So the breaks do not start afresh at the top of each page's first line: 39 lines (624 points) leave 7 points of a 631-point stretch, and the line that crosses the first grid line starts the second page 7 points above it; after two pages that overhang is 14 points, after three 5, and a page holds 40 lines when the overhang lets them (640 points from 14 points above the grid line ends at 626).
- **Where the page's text lies on paper.** Each page covers the column from the top of its first line to the top of the next page's first line; the last page covers it to its grid line. That stretch is centred on the paper (792 points), rounded down. A full page of 39 lines (624) starts at 84, of 40 lines (640) at 76, of 35 lines of 18 points (630) at 81; a single page, whose stretch is the whole 631, at 80; a last page, whose stretch is 631 points plus its overhang, a few points higher (77, 73).

Line heights in this table follow the ruler's line spacing: the default is "at least 16 points", so 9- and 10-point Geneva lines are 16 points apart too, and 14, 18, 24 and 36 point lines 18, 22, 28 and 45 (P3, one run each).

Why 631 points: it is 792, less 31 (the paper below the LaserWriter's printable area), less the two 65-point header and footer heights, but that is a guess; experiment P4 changes the header and footer heights.

The clip rectangle is one point taller than the page's lines (625 for 39 lines of 16), except on a page with a single line, where it is as tall as the line (16).

## Open questions

- What sets the 631-point grid (P4: header and footer heights; paper size, the printer, Reduce or Enlarge).
- Lines of different heights on a page, widows, and Keep with next; a line taller than a page.
- Headers, footers, footnotes and page numbers on paper; Page Setup's reduction, landscape, two columns.
- The Print dialog's own options: Reverse order, Odd Only, Even Only.
