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
- **Where the page's text lies on paper.** Each page covers the column from the top of its first line to the top of the next page's first line; the last page covers it to its grid line. That stretch is centred on the paper (792 points), rounded down; with unequal header and footer heights, between them (P4 below). A full page of 39 lines (624) starts at 84, of 40 lines (640) at 76, of 35 lines of 18 points (630) at 81; a single page, whose stretch is the whole 631, at 80; a last page, whose stretch is 631 points plus its overhang, a few points higher (77, 73).

Line heights in this table follow the ruler's line spacing: the default is "at least 16 points", so 9- and 10-point Geneva lines are 16 points apart too, and 14, 18, 24 and 36 point lines 18, 22, 28 and 45 (P3, one run each). A paragraph is parted wherever the grid falls: no line of it is held back or brought along to keep a first or last line from standing alone (P12 text2, P17 fractimes: a page or column ends with a paragraph's first line; P17 sethf: a page starts with a last line).

Experiment P4 (each variant once) printed the 100-line document with other header and footer heights, written into the file (spec/file-format.md, 0x11e and 0x120):

| Header, footer | Pages: lines (top of the text in points from the paper's top) |
|---|---|
| 65, 65 | 39 (84), 39 (84), 22 (73) |
| 108, 65 | 36 (129), 37 (121), 27 (119) |
| 65, 108 | 36 (86), 37 (78), 27 (76) |
| 30, 30 | 43 (52), 44 (44), 13 (40) |

So the grid's spacing is the paper's height less the header and footer heights less 31 points: 631 with the defaults, 588 with a 108-point header or footer, 701 with 30-point ones. Each page's stretch is centred on the middle of the room between header and footer, (792 + header − footer) / 2 from the paper's top, which with equal heights is the middle of the paper. The same document with the 108-point header but without the "Set Header/Footer Height" flag printed the same pages. Where the 31 points come from is the subject of P8, below.

## Paper, Reduce or Enlarge, orientation (P8)

Experiment P8 (each variant once) opened the 100-line document, changed one setting in File ▸ Page Setup and printed it. With A4 and B5 WriteNow first said "The column width is narrower than it used to be. You may want to reduce your left and right ruler margins." Positions below are in the page's own points from its top edge: the driver's origin lies 31 points below it on US Letter, 54 on US Legal, 31 on A4, 3 on B5, 30 in landscape, and at 75 % everything is drawn at three quarters (the page is then 1056 of WriteNow's points tall, as the file's page height at 0x136 says, and the origin 41 below its top).

| Page Setup | Page height | Pages: lines (top of the text) | Window |
|---|---|---|---|
| US Letter (control) | 792 | 39 (84), 39 (84), 22 (73) | 631 |
| US Legal | 1008 | 52 (88), 48 (73) | 847 |
| A4 | 842 | 42 (85), 43 (77), 15 (79) | 681 |
| B5 | 708 | 34 (82), 34 (82), 32 (77) | 547 |
| Reduce or Enlarge 75 % | 1056 | 55 (88), 45 (73) | 895 |
| Landscape | 612 | 28 (82), 28 (82), 28 (82), 16 (76) | 451 |

All fit the model with the page height for the paper's: the window is the page's height less the header and footer heights less 31 points, and each stretch is centred between header and footer. So the 31 points are WriteNow's own, not the printer's unprintable edge, which differs from paper to paper (P9 below finds them). With the reduction the page is measured in WriteNow's points before reducing.

## Binding margins, landscape, fixed heights, Fractional Widths (P17)

Experiment P17 (each variant once) opened a document of 40 paragraphs of 26 words, in Geneva 12 or Times 12, changed Page Setup, printed and saved it.

- **Binding Margins** of 0.5 inch left and 0.25 inch right: the text's width is the paper's less both (the ruler and the page on screen are 558 points wide then, and the right margin is measured from there), and on paper everything lies the left one further to the right: lines start at 108 points from the paper's edge on every page. On screen the binding margins do not show.
- **Alternate**: on even pages the two change places; pages 1 and 3 were shifted by 36 points and page 2 by 18. The core takes the page's number, as odd and even headers do (P14); which counts here, number or place, was not tested.
- With two columns the text's width is divided: columns of 279 points, the first from 36 and the second from 315 points.
- **Landscape**: the page is 792 by 612 points, and the lines break at the same distance from its right edge as on upright paper; the pages held 28, 28 and 24 lines.
- **Set Header/Footer Height** with a header of 1.5 and a footer of 0.5 inch: header 108 and footer 36 points, and the pages follow the model above with those. Turned off again, both go back to 65. A header of eight lines does not make a fixed height grow, as it does otherwise (V3): the lines that start within 108 points are drawn and cut off there, on screen too.
- **Fractional Widths** changed no line break in Geneva 12; in Times 12 lines broke elsewhere (the second page started one word earlier). Tables' rows grow with their text ([tables.md](tables.md), T23). The widths it uses are in [layout.md](layout.md) (L11 to L14).
- How letters come to stand on paper (FW1, 18 documents, each twice): WriteNow gives the driver each stretch of a line in one format with its place, and the line breaks where it does on the screen. With Fractional Widths off the driver spreads the difference between the screen's widths and the printer's font over the stretch, the same amount after every letter and ten times as much after a space, so the stretch ends where it does on the screen. With it on, it prints the stretch in the font's own widths and gives places in whole points; a justified line is then sent in two parts, the second where the spaces begin that are a pixel wider. Off, every stretch stands exactly where WriteThen's core has it; on, all of the nearly 900 within half a point, but for one that is 0.73 off.
- After changing to **A4** WriteNow showed the alert about the narrower column and stopped responding after its OK, with a watch for a pointer (this document, twice); P8's and F5's shorter documents went to A4 without trouble.

The core's `print` tests compare eleven of the printouts, line by line.

## Page Wrap Factor (P9)

Page Setup's Page Wrap Factor field says 24 pts. in a new document. Typed by hand (once each), 6 to 64 made OK ask "Are you sure you want to change the page wrap factor?"; 0 to 5 and 66 and more kept the dialog open with the field selected. Experiment P9 (each variant once) set the factor in P8's 100-line document, confirmed with OK and printed:

| Page Wrap Factor | Pages: lines (top of the text) | Window |
|---|---|---|
| 24 (control) | 39 (84), 39 (84), 22 (73) | 631 |
| 6 | 40 (76), 41 (68), 19 (70) | 649 |
| 12 | 40 (76), 40 (76), 20 (71) | 643 |
| 30 | 39 (84), 39 (84), 22 (82) | 625 |
| 48 | 37 (100), 38 (92), 25 (85) | 607 |
| 64 | 36 (108), 37 (100), 27 (93) | 591 |

The window is the page's height less the header and footer heights less the Page Wrap Factor less 7 points; all else stays as in the model above. A factor of 65 kept the dialog open. The document keeps the factor at 0x134 of the root's tail: P11 (once each) put 6, 48 and 64 there, and WriteNow printed as P9 had with those factors. The core's `paginate` gets all 56 printouts of P1 to P5, P8, P9 and P11.

On screen, Go to Page… (⇧⌘G) with 2 scrolled the window to the second page, whose first line came lower in the window the larger the factor (once each): its top 122, 134, 142, 154, 158 and 174 pixels from the screen's top for factors 6, 12, 24, 30, 48 and 64. Between pages the window shows a grey band 10 pixels tall, framed above and below by a black line (factor 24).

Experiment P5 (each variant once) printed 100 lines of mixed sizes, and 100 lines of 12 point with page breaks (Format ▸ Insert Page Break, written by WriteThen's writer):

| Document | Pages: lines (top of the text in points from the paper's top) |
|---|---|
| 12 and 24 point in turn (lines of 16 and 28) | 28 (88), 29 (80), 29 (74), 14 (80) |
| 9, 18 and 36 point in turn (16, 22 and 45) | 23 (86), 23 (75), 22 (94), 23 (75), 9 (71) |
| page break before line 11 | 10 (80), 39 (84), 39 (84), 12 (73) |
| page breaks before lines 11 and 51 | 10 (80), 39 (84), 1 (77), 39 (84), 11 (77) |
| page break before line 40 | 39 (80), 39 (84), 22 (77) |

The model holds for mixed line heights unchanged. A page break starts the grid afresh at the line after it: the text after the break is paginated as a document of its own would be (the 90 lines after a break before line 11 give 39, 39 and 12, as the model gives for 90 lines; the 40 and the 50 lines after the breaks before lines 11 and 51 print as P3's lines40 and lines50 did), and the page before the break ends as a document's last page does, its stretch running to its grid line: 10 lines start at 80, as a single page does. A break where the page was full anyway (before line 40) adds no page, but its page starts at 80, not 84. All 41 printouts of P1 to P5 agree with the core's `paginate`.

The clip rectangle is one point taller than the page's lines (625 for 39 lines of 16), except on a page with a single line, where it is as tall as the line (16).

### Date and time fields (P16)

P16 (each variant once) inserted date and time fields (Insert Date/Time… as Updating Marker) in a new document, waited until the clock had moved on two minutes, and printed:

| Document | Printed |
|---|---|
| "On ", date field; "At ", time field; "Fixed ", fixed date | "On Wed, Dec 23, 2026", "At 8:02 AM", "Fixed Wed, Dec 23, 2026": the time of printing, not the 8:00 of the insertion |
| a header "Date ", date field, " time ", time field | "Date Wed, Dec 23, 2026 time 8:05 AM", centred as the text is |
| as the first, Show Markers on | the same text: markers never print |

Fields print the date and time of printing (the job's CreationDate gave the same minute each time), in the screen's forms, and take the width of their text. The core prints them from the session's clock (`wt_set_clock` before `wt_print_json`), and all three printouts match it.

### Keep on Same Page (P15)

P15 (each variant once; the last after a first run that did not print) printed 100 one-line paragraphs of Geneva 12 with some kept (Format ▸ Keep on Same Page, written by WriteThen's writer):

| Document | Pages: lines (top of the text in points from the paper's top) |
|---|---|
| lines 37 to 42 kept | 36 (80), 39 (84), 25 (77) |
| line 39 kept | 39 (84), 39 (84), 22 (73), as without keeps |
| lines 20 to 70 kept | 19 (80), 51 (from 12 points above the paper's top), 30 (80) |
| lines 1 to 35, a kept paragraph of ten lines, lines 37 to 100 | 35 (80), 39 (84), 35 (77) |
| the same, the paragraph not kept | 39 (84), 39 (84), 31 (73): the paragraph is parted |

A run of kept paragraphs that does not fit below the page's lines starts a new page, as a page break before it would: the page before ends as a section's last page (80 points down) and the grid starts afresh at the run. A run that fits stays where it is. A run longer than a page is not parted: its 51 lines went on one page, centred, so that the first and last of them lie beyond the paper's edges. WriteThen keeps a run that is higher than the window, as long as the paper has room for it (45 of these lines on US Letter), and lays out a longer one as if it were not kept, so that all of it is printed ([deviations.md](../docs/deviations.md)).

P18 (each variant once) kept other runs of 200 lines. After a run longer than a page the grid starts afresh at the next line:

| Document | Pages: lines (top of the text) |
|---|---|
| lines 20 to 70 kept (keepafter) | 19 (80), 51 (-12), 39 (84), 39 (84), 40 (76), 12 (78) |
| lines 1 to 50 kept (keepfirst) | 50 (-4), 39 (84), 39 (84), 40 (76), 32 (78) |
| lines 20 to 58 kept, 39 lines (keepexact) | 19 (80), 39 (84), 39 (84), 40 (76), 39 (84), 24 (74) |
| lines 20 to 59 kept, 40 lines (keepforty) | 19 (80), 40 (76), 39 (84), 39 (84), 40 (76), 23 (78) |

The run of 39 lines (624 points) fits the window of 631 and the grid goes on from it; that of 40 (640) does not, and the page after it holds nothing of the run's overhang. The core paginates the last two so.

### Tables on pages (P20)

P20 put tables of three rows, 64 points high, in P8's document of 100 lines with Insert Table, which leaves an empty line below each (every variant once; long, new, newlow, newlong, newpair and written at least twice). A table and the paragraph after it stay on one page, without being asked, as a kept run does:

| Document | Pages: lines, and where the table is |
|---|---|
| a table behind line 10 (early) | 34 with the table, 39, 27 |
| behind line 37 (low) | 37; the table, the empty line and 34; 29 |
| behind line 35: it fits, the line below it does not (edge) | 35; the table, the empty line and 34; 31 |
| as low, line 37, the table and the empty line kept (lowkept) | 36; line 37, the table, the empty line and 33; 30 |
| as edge, line 35, the table and the empty line kept (edgekept) | 34; line 35, the table, the empty line and 33; 32 |
| between lines 30 and 31, line 31 a paragraph of 21 lines (longlow) | 30; the table and the whole paragraph and 14; 15 |

Two tables, the second in the line below the first, are one block in the file and one run: behind line 33, where the first alone would fit, both went to the next page (pair). With the same two in a block each, in a file of WriteThen's, the first stayed on the first page (newpair).

What does not fit on a page goes wrong. The run comes on a page of its own, in the middle of the paper, and the lines after it go on as if it had ended with the page's window of 631 points, so that some of them are on no page:

| Document | The table | On no page |
|---|---|---|
| a table of 30 rows, 631 points, and the empty line behind line 10 (full) | whole | line 49 |
| one of 31 rows, 652 points (tallin) | whole | lines 48 and 49 |
| nine tables of 64 points and their empty lines (many) | whole | lines 44 to 49 |

With a paragraph taller than a page in the run printing ends in a system error of type 10, on the first page, and the Mac has to be restarted: a table followed by a paragraph of 61 lines (long), and that paragraph without a table after Keep on Same Page (longkept, once).

The file's flag for the block decides it (0x01000000, see [file-format.md](file-format.md)). Without it the document of long printed whole, the paragraph parted as any other (newlong). But a table then goes to the next page as a tall line does (P18 tall and mid, below): full's table, 631 points, began 152 points above the paper's top, and ten of the 28 lines under it were below its end (newfull); of the one of 652 points alone in a document, whose rows are all on paper with the flag (tall), the upper 227 points were off it (newtall).

A table keeps its width when the columns get narrower. One of 468 points, made in one column, was printed whole after Number of Columns was set to 2: over the text of the second column (colsleft), and from the second column beyond the paper's right edge (colsright; once each, after the alert about the narrower column). The window shows it only as far as its column goes; WriteThen's shows it as it is printed.

The core keeps a table with the paragraph after it, each table by itself unless a file says that they are one run. A run with a table that is too tall for a page is parted: the table goes on a page by itself, and the lines round it follow as they come, so that all of them are on paper. Only a table that is itself taller than a page keeps the paragraph after it, if the paper has room for both. From the files that WriteNow saved it gets every line and every cell of these printouts, but for full, tallin and many.

## Headers, footers and page numbers (P6)

Experiment P6 (each variant once) printed 100 lines with a header and a footer of four centred paragraphs, as WriteNow makes them, the header's text in its last paragraph and the footer's in its first (written by WriteThen's writer), and F3's one-page documents with a header, a footer and a page number field as WriteNow saved them.

- The header is laid out from the paper's top edge: the last of its four 16-point lines, with its text, has its top at 48 and its baseline at 60 points from the paper's top. The footer starts at the paper's height less the footer's height (727): its first line's baseline lies at 739. The text between them pages as without them (P1 to P5): 39, 39 and 22 lines, at 84, 84 and 73.
- Each band is clipped to its height and to the printable area: the header draws in 31 to 65 points from the paper's top, the footer in 727 to 761. A six-paragraph header (H1 to H6) printed H1 to H5, the fifth line (64 to 80) only because it reaches into the band; H6 was left out, and the text below did not move. The footer likewise printed F1 to F5.
- The page number field prints the page's number: "Page 1", "Page 2", "Page 3" in the header and "- 1 -" … in the footer.
- With a header or footer only on the first page of a one-page document (F3's), the result is the same.
- Lines start where they start on screen, with the page number in place of the field: centred "Page 1" and "- 1 -" lie where the centred text with that number lies. F3's footer, made with Insert New Footer, whose block holds no paragraph records, printed centred: its paragraphs follow Footer Style.

## Footnotes (P6, P7, P10)

A one-line document with one footnote (F3's, P6) printed its line at 77 points from the paper's top instead of 80. Below the text, a rule half a point thick runs from the left margin for 117.5 points, 4 points above the notes. A note's first line is 18 points tall, as is a text line with a reference: the 9- or 10-point superscript number, raised 4 points, rises above a plain 16-point line.

Experiment P7 (each variant once) printed 100 lines of Geneva 12 with footnotes written as WriteNow makes them, and F1's superscript document:

| Footnotes | Pages: lines (top of the text in points from the paper's top), notes |
|---|---|
| on line 10 (note10, and on line 38: note38) | 38 (79) with the note, 39 (84), 23 (75) |
| on lines 10, 50 and 90 | 38 (79) note 1, 38 (79) note 2, 24 (74) note 3 |
| on lines 5 and 6 | 36 (85) notes 1 and 2, 40 (76), 24 (77) |
| a five-paragraph note on line 10 (82 points) | 34 (79) with the note, 39 (84), 27 (75) |
| on line 39 | 39 (80) without its note, 38 (80) with the note, 23 (75) |

A model that fits all of P6's and P7's printouts, line by line (the core's `print` tests):

- A page's notes are those whose references are on it. Their height comes off the page's window, and off every later window: the grid of P1 to P5 moves up by it. A line goes on the page when its bottom fits the window less the notes already there.
- A note goes on its reference's page when the line's bottom fits the window less the notes and itself; otherwise it starts the next page's notes, and the line stays (note39). A longer note is split (P10 below): its lines go below the reference's line as far as they fit, and the rest starts the next page's notes.
- A page with notes or references prints 6 points and its notes below its text, as part of the stretch that is centred between header and footer (P1 to P5): the stretch is its text, then 6 points, then its notes. On the last page, the text's part runs to the moved grid line as before. The rule lies 4 points above the first note.

Experiment P10 (each variant once) printed 100 lines of Geneva 12 with notes too long for their page, one note paragraph a line (a note's first line 18 points tall, the others 16):

| Footnotes | Pages: lines, note lines |
|---|---|
| 30 lines on line 10 | 10 with lines 1 to 29 of the note, 38 with its line 30, 40, 12 |
| 30 lines on line 30 | 30 with lines 1 to 9, 18 with lines 10 to 30, 40, 12 |
| 60 lines on line 10 | 10 with lines 1 to 29, 8 with lines 30 to 60, 40, 39, 3 |
| 20 lines on line 10 and 20 on line 12 | 12 with the first note and lines 1 to 6 of the second, 26 with lines 7 to 20, 39, 23 |
| one line on each of lines 1 to 60 | 18 with notes 1 to 17, 17 with notes 18 to 35, 18 with notes 36 to 52, 29 with notes 53 to 60, 18 |

With a note on every line, the last line on a page keeps its note back to the next page when it does not fit (lines 18 and 53). The grid moves up by each page's note lines as before: the third page's 40 lines are what the moved grid leaves room for. The page with the rest of a note prints the rule above it as above any note. The core's `print` tests get every line of P6's, P7's and P10's printouts: text, position and rule.

## Headers for odd and even pages (V6)

Experiment V6 (each variant once) opened 100 lines, made a header (or footer) at the start of the text with Insert New Header, unchecked Even or Odd on its bar in Header/Footer View (spec/screen.md), printed the three pages and saved the document.

- With Even unchecked, the header ("Head") was printed on pages 1 and 3 only; with Odd unchecked, on page 2 only; with both checked, on all three. A footer with Even unchecked was printed on pages 1 and 3.
- Two headers made one after the other, the first with Even unchecked ("Odd head") and the second with Odd unchecked ("Even head"), gave "Odd head" on pages 1 and 3 and "Even head" on page 2.

So odd and even pages each follow their own headers: a page shows the last header whose marker lies on or before it and that is for pages of its kind, or else the header the document starts with. Footers likewise. The core's `print` tests include all five printouts.

## Numbering (P14)

Experiment P14 (each variant once) printed 100 lines written by WriteThen's writer with Page Setup's numbering fields put into the file's root tail (spec/file-format.md):

- Starting Page Number 5 (0x130) numbered the three pages 5, 6 and 7 in the header's page number field.
- A header for odd pages only, with Starting Page Number 2, was printed on the second sheet only, numbered 3: odd and even are the pages' numbers, not their places.
- The footnotes' Starting Number 5 (0x144 holds 4) numbered the two notes and their references 5 and 6.
- With Auto-Number Footnotes off (0x8000 of 0x132 cleared), neither the references nor the notes showed a number, on paper or on screen, and the notes' text started at the left margin: the hidden numbers take no room. The references' lines in the text then kept the height of 16 points of a line without a reference; the notes' lines were 18 points high, as with the raised number shown (two runs).

The core's `print` tests include all four printouts.

## Columns (P12, P13)

Experiment P12 (each variant once) set Number of Columns in Page Setup, which brought the alert about a narrower column width, and printed 100 one-line paragraphs and twelve paragraphs of 26 words; P13 (each once) printed documents written with the number of columns in the file.

- Each column is the paper's width divided by the number of columns (306 points with two, 204 with three), rounded down to a whole point: four on paper 595 points wide begin 148 points from each other in the window (T22 columns4, twice; printing it was not tried). A paragraph's indents are measured within its column: with two columns, lines start at 72 and 378 points from the paper's left edge, and the 26-word paragraphs break into lines of at most 162 points.
- Each column holds one window of the column of text, as a page does with one column (631 points with the default page): the text runs down the first column, then the second, then on to the next page. 100 lines in two columns gave 39 and 39 lines on the first page and 22 on the second; in three columns 39, 39 and 22 on one page.
- All columns of a page start at the same height. The page's stretch, centred as before, is its tallest column's; the last column's stretch runs to its grid line, as a last page's does.
- A column shorter than that is spread to the same height: the difference goes into the gaps between its lines, the same in each, and where it does not divide, one point more in the last gaps:

| Document | Columns' lines (points short) | Gaps between lines |
|---|---|---|
| 50 lines, 2 columns | 39 (14), 11 | the last 14 of 38 one point more |
| 100 lines, 3 columns | 39 (21), 39 (21), 22 | the last 21 of 38 one point more |
| 50 lines, 2 columns, Page Wrap Factor 6 | 40 (18), 10 | the last 18 of 39 |
| 30 lines of 24 point (28 tall), 2 columns | 22 (30), 8 | all 21 one point more, the last 9 two |
| 200 lines, 2 columns, page 2 | 40, 39 (16) | the second column's last 16 of 38 |
| 200 lines, 2 columns, page 3 | 40, 3 (6) | the last column's two gaps three points more each |

The core's `print` tests get every line of P12's and P13's printouts, 30 printouts with P6, P7 and P10.

### Breaks, notes, headers and kept text with columns; what is longer than a page (P18)

P18 (each variant once) printed one-line paragraphs of Geneva 12, 100 where nothing else is said, written by WriteThen's writer. "|" parts columns:

| Document | Pages: lines (top of the text in points from the paper's top) |
|---|---|
| 40 lines, one column, a column break before line 11 (colone) | 10 (80); 30 (80) |
| two columns, a column break before line 11 (coltwo) | 10 \| 39 (80); 39 \| 12 (73) |
| two columns, column breaks before lines 11, 21 and 31 (colthree) | 10 \| 10 (80); 10 \| 39 (80); 31 (77) |
| 60 lines, two columns, a column break before line 50 (collast) | 39 \| 10 (77); 11 (80) |
| two columns, a page break before line 11 (pagetwo) | 10 (80); 39 \| 39 (84); 12 (73) |
| two columns, a page break before line 50 (pagelast) | 39 \| 10 (77); 39 \| 12 (77) |
| three columns, a column break before line 11, a page break before 21 (colpage) | 10 \| 10 (80); 39 \| 39 \| 2 (73) |
| two columns, a note on lines 10 and 50 (note) | 38 and note 1 \| 38 and note 2 (79); 24 (77) |
| two columns, a note of five paragraphs on line 45 (notelast) | 39 \| 34 and the note (79); 27 (75) |
| two columns, a note of 30 paragraphs on line 10 (notelong) | 10 and 29 of the note \| 38 and its last (79); 40 \| 12 (76) |
| two columns, a note on line 10, one of 20 paragraphs on line 50 (notes) | 38 and note 1 \| 19 and note 2 (79); 39 \| 4 (74) |
| two columns, a header and a footer (bands) | 39 \| 39 (84); 22 (73) |
| two columns, lines 37 to 42 kept (keep) | 36 \| 39 (80); 25 (77) |
| a note of 120 paragraphs on line 10 (huge) | 10 and 29 of the note (79); 39 of it (84); 40 of it (76); 27 and its last 12 (81); 39 (84); 24 (73) |
| 10 lines, a note of 80 paragraphs on the last (hugelast) | 10 and 29 of the note (79); 39 of it (84); its last 12 (300) |
| 20 lines, the same on line 10, a page break before line 11 (hugebreak, twice) | the same three pages and an empty one: lines 11 to 20 are not printed |
| three columns, a note on line 10 (notethree) | 36, line 10 being two, and the note in three \| 39 \| 26 (75) |
| line 10 of 700 points, more than a page's window (tall) | 9; 27, some beyond the paper; 39; 25 |
| the same of 900 points, more than the paper (taller) | 9; 14, some beyond the paper; 40; 37 |
| line 25 of 300 points (mid) | 24; 37, three beyond the paper; 39 |
| line 35 of 200 points (midlow) | 34; 33; 33 |

- A column break goes on at the top of the next column, a page break at that of the next page's first column; both end a section and start the grid afresh. In the last column, and in a document of one column, a column break starts a new page.
- All that holds for a page holds for a column: a note goes at the foot of the column its reference is in, a kept run that does not fit goes to the next column, and what does not fit of a long note goes to the foot of the next column.
- A note is laid out in the column's width, not the paper's, and so it is in Footnote View (notethree: columns of 204 points).
- Each column with notes has a rule of its own. It starts where its first note line starts, a first-line indent counted, and is a quarter of the width between that line's margins long, rounded down, and half a point: 82.5 points with columns of 306 points and an inch of margin, 117.5 with one column of 612; with a note's ruler from 2 to 5 inches it starts there and is 54.5 long (noteruled), with first lines from 1.5 inches there and 63.5 (notefirst).
- In a column that is spread to the height of the page's tallest, the notes' lines and the gap above them are spread along with the text's (notelong).
- Headers and footers are as with one column: across the paper, once a page.
- A note that fills the pages after its reference has them alone: the text goes on below the note's end. With no text left, the last page is centred on the note's lines (hugelast). Text behind a page break after such a note is lost to WriteNow: the window's last page is as empty as the paper, though the text is in the document (hugebreak); WriteThen shows and prints it. WriteNow draws the rule on such pages through the note's first line, 8 points lower than above notes with text on the page; WriteThen keeps it above the line.
- A line taller than a page has the top of a page, and the lines below it follow as far as the grid it leaves lets them. What lies beyond the paper is not printed. WriteThen differs there: "Pictures and tall lines on pages" below.

The core's `print` tests get every line and rule of these, but for mid, tall and taller, the rule of the pages with a note alone and the text of hugebreak that WriteNow leaves out.

### The room of numbers (P18 notewidths and notenarrow, P19)

Documents in Geneva 12 whose paragraphs' rulers grow or shrink by a point from line to line show where lines with a number in them break (each variant once: 24 references, 24 notes both ways, 26 page numbers from page 1 and from page 98).

- For breaking lines a footnote reference, a note's number and a page number have room for three digits, whatever the number: a line that ends in one goes to the next line when the text and three digits do not fit, with "9" as with "10" and "98".
- Placed, a number has the width of its own digits: the text goes on right behind them, and a right-aligned or centred line stands where the text with that number does (refplaces, pages).
- Numbers of four digits were not tried; the core gives them their own width for both.

### Pictures and tall lines on pages (P21, P18)

P21 put pictures 200 points wide and 300 high ("high") before the text of lines of P8's document, with Insert Document/Graphic (each variant once, threekept and looserun twice). A line with one is 304 points high; 39 lines of 16 fill a page.

| Pictures | Pages: lines |
|---|---|
| line 25 (high25; loose, with Allow to Cross Page after it) | 24; 21, from 25; 39; 16 |
| line 35 (high35) | 34; 21; 39; 6 |
| line 25, "box" of 100 by 60, or "thin" of 100 by 9, allowed to cross the page (loosebox, loosethin) | 36; 39; 25 and 39; 39; 22 |
| line 10 (high10) | 21; 39; 40 |
| line 37, "box" of 100 by 60 (box37) | 36; 36; 28 |
| lines 25 and 26 (two) | 24; 3; 39; 34 |
| lines 3, 4 and 5 (three) | 3; 3; 39; 40; 15 |
| lines 25, 26 and 27, all chosen and allowed to cross the page (looserun) | 24; 2; 21; 39; 14 |
| lines 3 and 4, kept together, then allowed to cross the page (keptloose) | 3; 21; 39; 37 |
| lines 3 and 4, chosen together and kept: a run of 608 points (twokept) | 2; 3; 39; 40; 16 |
| lines 3, 4 and 5, chosen together and kept: a run of 912 points (threekept) | none: printing ends in a system error of type 3 |

- A picture's paragraph is a kept run of its own, also next to another ([file-format.md](file-format.md)), so it goes to the next page when it does not fit, with the grid starting afresh, and pictures below each other are parted.
- Allow to Cross Page does not reach it: after the command each picture's paragraph is still kept, by itself (loose, looserun, keptloose, loosebox). One with a picture of 9 points, which leaves its line 16 points high, is let go (loosethin), and so is a horizontal line's (MK7 hline, once). Between 9 and 60 points nothing was tried: WriteThen lets go what is not higher than the paragraph's line spacing.
- WriteThen parts a kept run with pictures that is taller than the paper has room for: each paragraph with a picture is a run of its own there, and the other lines go on the pages as they come. Before, it wrote pictures below each other as one run, so its older files have such runs of their own; three pictures of 300 points came on one page, 916 of 792 points.

A line that is not kept, high because of its letters or its line spacing, goes to the next page too, but the grid goes on: that page reaches to the grid's next line, and so is higher by what was left empty above the line. WriteNow then prints beyond the paper: with line 25 of 300 points, 247 of them left over (P18 mid, once), the second page has lines 25 to 61, the last three below the paper's end; with line 10 of 700 or 900 points (tall, taller) ten lines and more. With line 35 of 200 points, 87 left over (midlow, once), all is on the paper. WriteThen does as WriteNow while the page stays 31 points from the paper's edges, where a LaserWriter prints; if it would not, the grid starts afresh at the line, and a line taller than the page's window has a page by itself.

### All of it, and on the paper

The core's `whole` module looks at a document's printed pages: every line of the main text and the notes and of the tables in them is there once, and lies on the paper. Its test does so for documents of random paragraphs, kept runs, breaks, tables, pictures, notes, columns and margins, and `wnmonkey` for what its random sessions make. What may lie beyond the paper is a picture or a table wider than the text; a line with tabs whose stops lie beyond a narrow column; and a line, picture or table that is itself taller than the room. A header and footer that leave no room for text, and what lies in them, are not looked at.

## Left out

- The Print dialog's Reverse order, Odd Only and Even Only: they choose among pages that are made already, and the system's Print dialog, which WriteThen shows, has its own.
- Whether another printer driver (ImageWriter, StyleWriter) changes the 7 points beyond the Page Wrap Factor: there are no such printers any more.
