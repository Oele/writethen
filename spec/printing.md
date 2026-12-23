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

| Document | Page | Top of the first line | Lines |
|---|---|---|---|
| one line, seven lines, five lines | 1 of 1 | 80 points from the paper's top | all |
| sixty lines | 1 of 2 | 84 | Line 01 to Line 39 |
| sixty lines | 2 of 2 | 77 | Line 40 to Line 60 |

Thirty-nine lines of 16 points (624 points) fit on the first page. Why the top of the text moves by a few points from page to page is not yet known; experiment P1 prints longer documents to find out.

## Open questions

- Where a page ends: the text area's height, and what decides it (margins, header and footer heights, widows, Keep with next).
- The top of the text per page (the table above).
- Headers, footers, footnotes and page numbers on paper; Page Setup's reduction, landscape, two columns.
- The Print dialog's own options: Reverse order, Odd Only, Even Only.
