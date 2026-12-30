# Layout: breaking lines

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, default ruler (text from 1" to 7.5", 468 pixels; tab stops at 1.5", 2" and 6"). The experiments type a paragraph and save it as "Text with line breaks", which ends every line with a carriage return, so WriteNow's own line breaks can be compared exactly. Each variant ran once.

- L1: one paragraph of fixed text in 13 fonts, sizes and styles.
- L2: 14 documents for soft hyphens, tabs, justified text, sizes without a bitmap font, the other styles, and bold in fonts that have a TrueType bold.
- L3: 10 texts made, from the fonts' widths, so that one question decides where the first line ends.
- L4: line heights and baselines (below).
- L11 to L14: 626 paragraphs that WriteThen wrote, in nine fonts, sizes from 9 to 36 points and all styles, with and without Fractional Widths, opened by WriteNow and saved with its line breaks (22 documents, each once). L15 and L16: the insertion point and clicks in italic text.
- L17: 22 documents of short paragraphs that WriteThen wrote, printed by WriteNow to PostScript, which gives the place of every stretch of text: 3395 lines. Five of them hold the text of five others, with Fractional Widths on. Each ran once, two of them again after a change. In eleven of them the first screen, 336 lines, was compared word by word as well.
- FW1: 18 documents that WriteThen wrote, nine texts with Fractional Widths off and on: an ordinary letter in Geneva, New York, Times, Helvetica, Courier and Monaco, in 12 points and parts of it in 9, 10, 11, 14 and 18; rows of bars, which show in a photograph where every character stands; justified, centred, right-aligned and tabbed lines; and a table whose cells wrap. Each was saved with its line breaks, photographed and printed, twice, with the same result. A nineteenth, `widths`, measures a paragraph ("Other fonts than WriteNow's" below).
- FW2: the height of a line whose Return is in another font (twice).
- L19: how far nine fonts reach above and below the baseline, in every size from 4 to 127 points and with ten styles in seven of them: nine documents that WriteThen wrote, printed by WriteNow (twice, with the same result).

WriteThen's line breaker (`core/src/layout.rs`) lays out each of these documents with the lab's font widths and is tested against WriteNow's lines: all agree.

## Widths

On screen, WriteNow measures text with the screen fonts at 72 pixels to the inch, in whole pixels, with no space added between characters.

- A size that has a bitmap font is measured with the bitmap font's widths (L1: Geneva 9, 10, 12, 14 and 24; Times, Courier, Helvetica, New York and Palatino 12).
- A size that has none is measured with the TrueType font's device widths for that size, from its hdmx table (L2: Geneva 11, Times 13).
- A style is drawn from the plain bitmap font when there is no bitmap of that style at that size, even when there is a TrueType font of that style: Times 12 bold and Helvetica 12 bold are measured as the plain bitmap plus one pixel per character, not with Times Bold or Helvetica Bold.
- Styles drawn from the plain font change each character's width by: bold +1, outline +1, shadow +2, condense −1, extend +1 (Geneva 12 in L1 and L2; Geneva, Courier and the other fonts not named below at 9 to 36 points in L11 and L14). Italic and underline add nothing to a character (see "Italic text"). Each of these values is the only one that gives WriteNow's lines: one more or one less changes the lines of that document.

- Times, Helvetica, Palatino and Symbol add what their family record says for the style, a part of the size: in 4096ths of the size, outline 256, shadow 341, condense −341, extend 341, and bold 341 in Times and Helvetica, 119 in Palatino, 0 in Symbol. The styles' amounts are added up and rounded to the nearest pixel: shadow adds 1 pixel at 9, 12 and 18 points, 2 at 24 and 3 at 36, outline with shadow 1 at 9, 3 at 18 and 24, and 5 at 36 (L11, L14). The family record's flags tell the two kinds of font apart: 0x2000 set, or 0x1000 clear, means whole pixels as above.
- With several styles, the font drawn from is the one with the most of them and no others: at 36 points, where there is no bitmap font, bold with shadow is the TrueType bold with the shadow's extra (L14).

### Fractional Widths

With Page Setup's Fractional Widths on (L11, L12, L14: 287 paragraphs):

- Where there is a bitmap font of the size, Times, Helvetica, Palatino and Symbol take their widths from the family record's glyph-width tables (4096ths of the size), not rounded; a style without a table of its own adds the amounts above, not rounded either. Geneva, Chicago, Monaco and New York keep the bitmap's whole widths and extras, so their lines do not change. Courier has tables, but its flags say not to use them (0x4000): it keeps the bitmap's widths and adds the record's amounts, which for bold, outline and shadow are 0, so that its styled lines are longer than without Fractional Widths.
- Where there is none, all fonts take the TrueType font's advance widths, not rounded, and the same extras.
- A character's width counts in 256ths of a pixel, rounded down: with finer or coarser steps, or rounded to the nearest, some of these paragraphs break elsewhere.
- Each run of characters in one format counts as whole pixels, the nearest: a line of 468.46 pixels fitted in 468, one of 468.69 did not (L11), and in mixed lines only this rounding gives all nine paragraphs of L12. That holds for the last run of a centred or right-aligned line too, and for the text at a centre or right stop and before the point at a decimal one: thirteen bars of 2.40 pixels end at a right margin as if they were 31 wide, not 31.2 (FW1 bars).

What the setting does (FW1):

- A line on paper is always the line on the screen, with the setting on or off: WriteNow lays text out once, for the screen's widths, and never for the printer's. All 18 documents broke in the same places in the window and on paper, table cells too.
- Off, every character on the screen stands on a whole pixel. On, it stands on the pixel nearest to its exact place, so the room between two of the same letters differs by a pixel here and there.
- On paper the printer's letters have widths of their own. Off, each stretch of text gets the room it has on the screen, and the driver spreads the difference over its letters, ten times as much at a space as at a letter. On, there is little or no difference, and the letters stand as their font has them ([printing.md](printing.md)).
- It matters where a font's exact widths are not whole pixels: in Times and Helvetica, and in the others at sizes without a bitmap font. In the six letters it moved the ends of 73 of 200 lines in Times and Helvetica; in Geneva, New York and Courier of 35 of the 50 lines in 11 points and of none of the 325 others; and in Monaco of lines in 11, 14 and 18 points, but none in 9, 10 and 12.
- A justified line gives its spaces whole pixels with the setting on as well, the ones left over to the last spaces.

Open: Times 17, a size without a bitmap font, stood on the screen with 3.64 pixels from bar to bar with the setting off, though it was laid out and printed with 3 (FW1 bars, twice).

### Italic text

Italic text keeps room for its slant: half its font's ascent, rounded down (6 pixels in Geneva 12, 4 in Times 12, 18 in Geneva 36). In outline or shadow the ascent is one more (Times 12: 5). This holds with and without Fractional Widths (L12, L13).

- Plain text after italic text starts that much further to the right.
- A line that ends in italic text must have that room before the right margin, also when it is right-aligned, centred or justified, or ends at a right tab.
- A tab after italic text starts that much further to the right too (L17 italics).
- On paper the lines break in the same places, but nothing is moved for the slant: plain text follows italic text directly, and centred, right-aligned and justified lines and text at tab stops are placed as if the room were not there (L17 italics, justify, slants, f-italics; in the window the same documents have it).
- From italic text to other italic text no room is kept, whatever the fonts, sizes and other styles (L13).
- Inside italic text the insertion point stands half the room further right than the character's edge, rounded down (3 pixels in Geneva 12 and Times 18), and after its last character the whole room; the ends of the highlight are in the same places (L15, L16).
- Clicks count from the characters' edges without that shift, the end of the italic text without its room (L16). After a click at the end of an italic word with plain text after it, the insertion point stood at half the room, not at the whole room as after the arrow keys; WriteThen always shows it at the whole room.

The widths are lab data read from the System's fonts (`harness/fontmetrics`) and never go into this repository.

### Other fonts than WriteNow's

A computer of today has other fonts of these names, or others in their place, and laid out with their widths text breaks elsewhere. So that lines end near where they do in WriteNow, WriteThen knows one number for each of eight fonts and each size: how many pixels wide one paragraph of ordinary English is in WriteNow, with Fractional Widths off and without styles (`ffi/src/classic.rs`, which has the paragraph too). No letter's own width is in it. The shell's font is measured with the same paragraph, and the difference, divided by its 424 characters, is the amount by which every character of that font and size stands further from the next, or closer to it, on the screen and on paper. In Geneva 12 that is 0.38 points with the Geneva of macOS and 0.14 with Verdana; in Times 12 it is −0.08.

- Measured in Geneva, New York, Times, Helvetica, Courier, Monaco, Palatino and Chicago at 9, 10, 11, 12, 13, 14, 16, 18, 20 and 24 points, and at 72, from which the other sizes follow in proportion.
- To measure it again: FW1's document `widths` has the paragraph right-aligned in every font and size, and `experiments/fw-widths.py` adds up where its printed lines start (run twice, and twice more with Palatino and Chicago; all 88 numbers are those of the lab's font widths).
- Styles follow the rules above: bold makes each character a pixel wider where there is a bitmap font of the size, and so on. In sizes without one, bold in Times, Helvetica, Courier and Palatino is a font of its own, there and here, and gets the plain font's amount.
- **Another font in its place.** New York's letters are large for their size: in 12 points a small x is 7 pixels high, in 14 points 8 (BS1 ny, twice), and a character of the paragraph is 0.51 of the size wide. Georgia has 0.43 and the system's serif of macOS 0.47, and with all of the difference between the letters New York looked loose. So a font that stands in for another is set larger, by a fifth at most, until ordinary text is as wide as in the old font: 0.43 of the size for a character in Palatino, 0.48 in Geneva, 0.51 in New York, 0.55 in Chicago and 0.6 in Monaco. Georgia becomes 18 in a hundred larger, macOS's serif 6 to 15, more in larger sizes, DejaVu Serif 1. What is left between the letters is 0.1 points or less at 12 and 14. The lines do not get higher by it.
- **Bold.** WriteNow makes a letter bold by drawing it again a pixel to the right, so the letter itself gets wider, and bold fonts are not as much wider than plain ones. WriteThen draws bold letters up to 8 in a hundred wider than their font has them, sideways only, and puts what is then still missing between them: 0.23 points in Times 12 in place of 0.63, none in Helvetica 14 in place of 0.44.
- With Fractional Widths on, text is as wide as the shell's fonts are, those set larger in their larger size.
- Every other font is as wide as the shell has it, whatever the setting.

How near that comes, in 323 old documents (76 of WriteNow, 247 of MacWrite, none of them in this repository): of the lines that wrap, how many in a hundred end where no line ends in WriteNow. A line that breaks elsewhere takes those after it in its paragraph along. WriteNow's lines are the core's with the lab's widths, which are the same in every experiment above.

| Documents | Widths | macOS | Windows fonts | Linux fonts |
|---|---|---|---|---|
| Fractional Widths off, 14,124 lines | the fonts' own, in the document's size | 69.6 | 61.4 | 59.2 |
| | all of the difference between the letters | 24.4 | 24.1 | 24.5 |
| | as built | 24.9 | 24.3 | 24.9 |
| Fractional Widths on, 999 lines | the fonts' own, as built | 48.4 | 41.0 | 42.3 |

The fonts: on macOS its own, with the system's serif for New York and its semibold for Chicago; for Windows Verdana, Georgia, Times New Roman, Arial, Courier New, Consolas, Palladio and, in place of Segoe UI, Noto Sans; for Linux DejaVu, Liberation, Palladio and Noto Sans. The same documents' longer paragraphs set in one font and size at a time, 9 to 18 points, 381,779 lines: 19 to 20 in a hundred as built on each of the three. As built, Courier and Monaco break nearly as in WriteNow (about 1 in 100 elsewhere at most); Times 12 differs in 14 or 15 of 100 lines, Helvetica 12 in 15, New York 12 in 22 to 25, Palatino 12 in 24 (83 with its own widths), Chicago 12 in 28 or 29, Geneva 12 in 34 to 36. Bold is as near: Times 12 27, Helvetica 12 16, New York 12 22 to 31. Letters that are wider themselves come a little less near than letters further apart, since WriteNow adds the same pixel to an i and a w: with all of it between the letters Times 12 bold was at 24 and New York 12 bold at 19 to 22. In a few cases the amount makes it worse than the font's own widths (Geneva 10 on macOS 44 after 39, Times 10 27 after 25). Bold Palatino 9, a size without a bitmap font, is not near at all (95 of 100, the font's own 91): WriteNow's is wider than both fonts say. Whole points for each character are much worse in places (Helvetica 9: 87 of 100, where the font's own widths have 20).

## Where a line breaks

- A line takes as many words as fit between the paragraph's indents; the first line starts at the first-line indent.
- Text may end exactly on the right margin: a line whose last word ends at 468 pixels keeps it; at 469 the word goes to the next line (L3, L17 edges).
- The spaces after the last word stay on the line and may stick out past the right margin; the next line starts with the next word (L3: six spaces, of which the first five cross the margin).
- A line may also break after a hyphen inside a word ("well-" / "known" in Geneva 14 and in Geneva 12 bold, "razorback-" / "jumping" in Geneva 12) and after an em dash (L3: "alpha—" / "bravo"), between two hyphens too (L17 more: "--", "-—", rows of 100 and 300 hyphens). The hyphen or dash must stay clear of the right margin: one that ends exactly on it is no place to break (L17 edges, breaks). At the end of the paragraph, or before a space, it may end there.
- It does not break after an en dash or a slash, nor at a non-breaking space (⌥space): in L3, "alpha–bravo", "alpha/bravo" and "alpha bravo" each went to the next line whole, although the text up to and including the en dash, slash or space fitted. (The slash variant ran twice: the first time some typed characters were lost and the slash never reached the margin.)
- Nor does it break after or before any other sign: L17 (signs, wide) has 60 signs inside a word that crosses the margin, brackets, quotes, stops, a question mark and an ellipsis among them, and only the hyphen and the em dash let the line break.
- A word longer than a whole line goes to a line of its own and is broken after the last character that fits: "Start " stays alone on the first line, then 66 of the 90 x's (462 pixels; a 67th would make 469), then the rest of the word and the text after it.
- Justified text breaks into the same lines as left-aligned text (L2, Geneva 12).
- A note's number, a footnote reference and a page number have room for three digits where the line breaks, whatever their own number, and their own width where they are placed ([printing.md](printing.md), P18 and P19).

### Soft hyphens

A soft hyphen (⌘-) is a break opportunity. Where a line ends at one, WriteNow draws a hyphen there; elsewhere it is invisible and takes no room (L2, Geneva 12 and 14: "su" / "percalifragilisticexpialidocious", "supercali-" / "fragilisticexpialidocious"). The hyphen must fit too: in L3, "in-com-pre-hen-si-ble" broke as "in-" / "comprehensible" where "incom" fitted but "incom-" did not; as other hyphens, it may not end on the margin itself (L17 edges). "Text with line breaks" leaves soft hyphens out, also at a line end.

### Tabs

A tab moves to the first tab stop right of where the text has reached; a stop exactly where the text ends does not count (L3: after a word ending on the 1.5" stop, the tab went to 2"). In a paragraph's first line, a left indent further to the right is a stop too, a left one: "Alpha⇥bravo" with the first line at 1" and the left indent at 3" has "bravo" at 3", after the stops in between and with or without other stops (L17 tabs, tabs2). There are no other implicit stops, and stops beyond the right margin do not count; one on the margin does.

When no stop is left before the right margin (L17 tabs, tabs2, breaks):

- The line ends before the tab: the tab starts the next line and moves to the first stop there (L2). A word that ends exactly on the right margin goes to the next line with the tab after it.
- In a line that has no stop at all after its start (the left indent of a first line does not help here), the tab stays and takes the rest of the line; what follows it goes to the next line, which is empty if the paragraph ends there.

A tab that fits changes where the line can break (L3 tabword; L17 tabs3, more):

- The line can no longer break at a place before it: "Alpha bravo⇥supercalifragilistic" breaks inside the long word, after the last character that fits, or right after the tab when none does.
- If there are spaces before the tab, the line can break right before it: "Alpha ⇥supercalifragilistic" puts the tab and the word on the next line. So it can before a second tab ("Alpha ⇥⇥super…", "Alpha ⇥ ⇥super…").
- Spaces after the tab are a place to break ("Alpha⇥ super…" breaks after the space), but not if there were spaces before the tab as well: "Alpha ⇥ super…" breaks before the tab, and the tab and the space then have a line to themselves if the word does not fit after them.

Experiment L7 (each variant run once) drags the default stops at 1.5" and 2" off a paragraph's ruler, adds stops of the other kinds, and reads from a screenshot where the text after a tab starts. The text a stop aligns is what follows the tab, up to the next tab or the end of the line.

| Stop | Text after the tab | Where it starts (paper x) |
|---|---|---|
| centre at 3" (216) | "Alpha bravo", 73 pixels | 179: centred on the stop, the start rounded down (216 − 36.5) |
| right at 3" | "Alpha bravo" | 143: it ends on the stop |
| decimal at 3" | "1234.5678" | 184: the full stop starts on the stop ("1234" is 32 pixels) |
| decimal at 3" | "Alpha bravo", no full stop | 143: as a right stop |
| centre at 1.25" (90) | "Alpha bravo charlie", 121 pixels | 72, where the tab is: the text does not go further left |
| right at 3", the text before the tab already past it | "X" | 432: the next stop, the default left stop at 6" |
| centre at 3", right at 5" | "Alpha" ⇥ "bravo" | 198 and 326 |

Text at a centre, right or decimal stop moves left as it grows, until it reaches the tab, and a character fits as long as the text so moved ends before the right margin (L17 tabs2: at a centre stop 1/2" before the margin, the first two words of a long text stand centred on the stop and the rest is on the next lines). The spaces where the line breaks do not count in the text's width; spaces before a tab, at the paragraph's end or right after the tab do. A decimal stop aligns on the first full stop, wherever it is ("Mr. 12.5", "12.34.56", "abc.def"), and not on a comma: "1234,56" stands as at a right stop (L17 tabs).

L18 typed 16 amounts and other texts at a decimal stop at 3" (216), twice, each time after a fresh boot, with the same result. The comma counts for nothing: "4,50", "1,234", "4,-", "1,2" and "1,23,456" end where "450" does, on the stop, "1.234,50" has its full stop on the stop and "4,50 p.p." its first one after the "p".

*WriteThen differs* ([deviations.md](../docs/deviations.md)): a decimal comma stands on the stop as a full stop does, if it comes before the text's first full stop. The text alone says which comma is one, never the interface's language or the look, so that a document is the same everywhere. It is one if all of this holds:

1. A digit stands before it, and it is the only comma of its number, the digits with the points and commas between them.
2. The digits before it have no full stop, or only ones that part thousands ("1.234,50"). Those are not the text's first full stop then.
3. One or two digits come after it and end the number, or "-" or "–" does, with no digit behind.
4. No full stop with a digit behind it comes later in the text, up to the next tab or the paragraph's end.

| At the comma | As in WriteNow |
|---|---|
| 4,50 · 1234,5 · 1.234,50 · € 4,- · 4,50 p.p. · 4,50 incl. btw | 1,234 · 1,234.50 · 1,23,456 · 1,2,3 · (3,-5) · 3.50 (see notes 1,2) · items 1,2 cost 4.50 · ca. 4,50 · 1.500 |

A lone pair such as "1,2" or "(10,20)" cannot be told from an amount, and its comma stands on the stop too.

### Leaders (LD2)

A tab can have a character that fills its room (LD1, [keyboard.md](keyboard.md)). LD2 opened 13 documents that WriteThen had written, with 450 leaders in all, photographed them and printed them; each once.

- The leader stands once in every *step*, which is as wide as the font says its widest character is: 15 pixels in Geneva 12, 12 in Times 12, 7 in Monaco 12. For a bitmap font that is the number in its header, for a TrueType size the one in its hhea table, scaled and rounded up (Geneva 13: 18, Geneva 36: 48). The styles add to it what they add to a character: 1 for bold, outline and extend, 2 for shadow, 1 less for condense (styles). It does not depend on the leader (signs), nor on Fractional Widths (f-fonts, f-sizes, f-stops).
- The steps count from the left edge of the paper, not from the tab, the margin, the column (cols) or the cell (LD1 cell2, cell3), so the leaders of lines below each other are in columns. Each stands at the left of its step.
- The first one stands further from the tab's start than half of what the leader leaves free of its step: more than 6 pixels for a full stop in Geneva 12, 3 of 15 wide, and more than 2 for a "W" (starts: from every pixel of a step, in six fonts and sizes).
- The last one's step ends before the text after the tab, and not right at it: before a tab stop at 225 the last full stop is at 195, before one at 226 at 210 (places, starts). A room smaller than that stays empty (small).
- A tab that takes the rest of a line that has no stop has its leader up to the right margin, there also in a step that ends on the margin, but on paper it has none (stops).
- In centred and right-aligned paragraphs, where a tab is a space, a leader has no room (aligned; LD1 center, right).
- The leader is in the tab's own font, size, colour and style: raised it stands higher, and the underlining of an underlined one goes on from the first to the end of the last one's step (styles).
- On paper the steps count from the left edge of what the printer can print on, 30 points in from the paper's with LaserWriter 8. Where 30 is no whole number of steps, the leaders stand elsewhere than in the window. WriteThen's pages have no such edge, so there they count from the paper's.

The core has all 450 where WriteNow printed them, first place and number, when it counts from 30 points; the places in the window were compared in the photographs.

## Alignment

Measured in screenshots and, in L17 (align, align2, halves, tabs3, justify), on paper: F2's centred and right-aligned "Alpha bravo charlie." (124 pixels wide, one line, each run once) and L2's justified paragraph, compared word by word with the same lines left-aligned in L1.

- A centred line starts half the spare room in: 73 + (468 − 124) / 2 = 245. With an odd number of spare pixels, or indents on half pixels (every other 1/16"), the start is rounded down.
- A right-aligned line ends on the right margin: it starts at 541 − 124 = 417.
- A justified line, except the paragraph's last, spreads the spare room over its spaces (not the spaces at its end): each space gets the same whole number of pixels, and the pixels left over go one each to the last spaces of the line. In all six lines of L2 this gives every word's position exactly; for instance 31 spare pixels over 11 spaces are 2, 2, then 3 for the other nine. The paragraph's last line stays left-aligned, and the lines break where they would left-aligned. In a line with tabs, only the spaces after the last tab get wider. Non-breaking spaces do not.
- Centred and right-aligned text has no first-line indent: every line goes between the left and the right indent.
- In centred and right-aligned text a tab is a space, as wide as one in its font, whatever the stops. It is still no place to break the line, by the rules above.
- The spaces at the end of a centred or right-aligned line do not count, but where they end the paragraph they do, if they all fit; with one space too many none counts. Spaces after a tab count as well, if they fit.
- If the next line starts with a tab that had room to start in this one, the line makes room for it as if it were its last character: "alpha bravo" (71 pixels), centred in 72 to 74 pixels before "⇥charlie", stands a pixel or two left of the left indent.

## Line heights and baselines

Every WriteNow document records the height in pixels of its text as WriteNow laid it out on screen (spec/file-format.md, index blocks), and experiment L4 adds documents of capital H's, whose baselines show in a screenshot (the row below an H's last row of ink). L4 has 26 variants: 24-point Geneva, Times, Palatino, New York, Courier, Helvetica and Symbol, Chicago 12, Geneva 26 and 30, Times 30 and 36, Palatino 30 and Helvetica 30 (sizes without a bitmap font), one 24-point H in a 12-point line, superscript, subscript, outline and shadow, line spacings of 8, 12, 20 and 24 points, and a fixed 16 points under 24-point text.

A paragraph's line spacing is 16 points in a new document. With flexible spacing, a line of S points centres the ascent and descent of the font of its first character in S, the odd pixel going below: the baseline is (S + ascent − descent) / 2 pixels below the top, rounded down, and the rest of S is below it. Text that reaches further (a larger font in the line, superscript or subscript, outline or shadow) makes the line taller, up to the highest ascent and down to the lowest descent; the centring uses the ascent and descent of the text where it would be without superscript or subscript. With fixed spacing every line is S pixels tall, with its baseline four fifths of S below the top, rounded down, whatever the font.

Experiment L5 (each variant run once) measures this against a reference: a first paragraph "HHHH" in Geneva 12 at 16 points (top at screen y 64, baseline 12 below it), then a paragraph of H's with the variant's spacing.

| Text | Spacing | Line height | Baseline below the top |
|---|---|---|---|
| Geneva 12 (ascent 12, descent 3) | flexible 14 | 15 | 12 |
| Geneva 12 | flexible 18, 19, 20, 21, 22, 23, 24 | the spacing | 13, 14, 14, 15, 15, 16, 16 |
| Geneva 12 | flexible 30, 40 | the spacing | 19, 24 |
| Geneva 9 (10, 2) | flexible 20 | 20 | 14 |
| Times 12 (9, 3) | flexible 20 | 20 | 13 |
| Geneva 24 (22, 6) | flexible 40 | 40 | 28 |
| Geneva 12 | fixed 12, 20 | 12, 20 | 9, 16 |
| Geneva 9 | fixed 16 | 16 | 12 |

Experiment L6 (the same method, each variant run once) adds:

| Text | Spacing | Line height | Baseline below the top |
|---|---|---|---|
| Times 12 (9, 3) | flexible 16, 17, 24 | the spacing | 11, 11, 15 |
| Helvetica 12 (10, 3) | flexible 20 | 20 | 13 |
| Courier 12 (10, 2) | flexible 20 | 20 | 14 |
| Palatino 12 (10, 4) | flexible 20 | 20 | 13 |
| New York 12 (12, 3) | flexible 20 | 20 | 14 |
| Monaco 9 (9, 2) | flexible 20 | 20 | 13 |
| Geneva 14 (14, 4) | flexible 24 | 24 | 17 |
| Geneva 18 (18, 4) | flexible 30 | 30 | 22 |
| Times 24 (18, 6) | flexible 40 | 40 | 26 |
| "HHHH " in Times 12, the rest Geneva 12 | flexible 20 | 20 | 13 on the first line (Times centred), 14 on the second (all Geneva) |
| Geneva 12 | fixed 10, 14, 24, 30 | the spacing | 8, 11, 19, 24 |
| Times 12 | fixed 24 | 24 | 19 |

- Bitmap fonts of 9 to 14 points give lines of 16 pixels with the baseline 11 or 12 below the top (Geneva 9, whose ascent is 10, included), but for three that reach over more: Geneva 14 gives 18 (ascent 14, descent 4), New York 14 (14, 3) and Symbol 12 (13, 4) give 17.
- At 24 points the lines are exactly ascent plus descent: Courier 22, Times 24, Palatino and Helvetica 25, New York 26, Geneva 28, Symbol 31; the baseline is the ascent below the top.
- One 24-point H makes its 12-point line 28 pixels tall, with all of the line's text on the 24-point baseline.
- Superscript text in Geneva 12 is 4 pixels higher and subscript 4 lower, and the line grows to hold it: a 12-point line with one superscript H is 20 pixels tall with its baseline at 16, with one subscript H 19. Other fonts and sizes move by other distances, and pictures are centred in the spacing by themselves: see [pictures.md](pictures.md).
- Outline drawn from the plain font reaches one pixel further up and down, shadow one up and two down: Geneva 12 lines of 17 and 18 pixels, baseline at 13. Both together reach one up and three down (L19, in all nine fonts).
- A size drawn from a TrueType font takes its ascent and descent from the font's hhea table, scaled to the size and rounded half up, the descender while still negative: Geneva 30 (ascender 30, descender −7.5 pixels) has lines of 30 + 7 = 37, Times 30 (22.5, −7.5) of 23 + 7 = 30, Helvetica 30 (23.1, −6.9) of 23 + 7 = 30, Palatino 30 (24.7, −8.3) of 25 + 8 = 33, Geneva 26 (26, −6.5) of 26 + 6 = 32.
- Each click on the ruler's larger or smaller line-spacing button changes the spacing by one point: four clicks from a new document's 16 give 20 or 12, eight give 24 or 8. With flexible spacing a line never gets smaller than its text: Geneva 12 at 12 and at 8 points still has lines of 15 pixels (ascent 12, descent 3).
- Fixed spacing gives every line exactly the spacing: Geneva 24 at a fixed 16 points has lines of 16 pixels, with the baseline 12 below the top, and each line's text is cut off at the top and bottom of its line.

The recorded heights of all 63 L1 to L4 documents and all 58 F1 to F3 documents (line spacings from 8 to 24 points, and fixed spacing among them) agree with this rule. L4 was run once per variant; its ten variants with TrueType sizes and spacing changes were run a second time, after the first run had missed the ruler.

The recorded heights of L5's 16 and L6's 17 documents agree too. L17 (fonts) has lines that start in one of nine fonts and sizes and go on in another, all 72 pairs, each with the second at the end and in the middle: they are centred on the first character's font.

### Ascent and descent of the nine fonts

L19 puts a line of each font, size and style, "HH" with flexible spacing of a point, between two lines of Geneva 12 and prints it: how far its baseline is from theirs gives the ascent and the descent. It ran twice, with the same result. Where the size has a bitmap font its measures count. All other sizes, below 9 points too, have the same parts of the size, the ascent rounded half up and the descent half down. A bitmap font that has just what these parts give is not in the table.

| Font | Ascent | Descent | Bitmap sizes of their own: ascent and descent |
|---|---|---|---|
| Chicago, Monaco | 1 | 0.25 | |
| Courier | 0.7539 | 0.2461 | 9: 8, 2; 10: 9, 2; 12: 10, 2; 18: 13, 4; 24: 17, 5 |
| Geneva | 1 | 0.25 | 9: 10, 2; 14: 14, 4; 20: 20, 4; 24: 22, 6 |
| Helvetica | 0.77 | 0.23 | 9: 8, 2; 10: 9, 2; 12: 10, 3; 24: 20, 5 |
| New York | 1 | 0.25 | 9: 10, 2; 18: 17, 4; 20: 18, 4; 24: 21, 5 |
| Palatino | 0.8228 | 0.2773 | 10: 9, 3; 12: 10, 4; 24: 18, 7 |
| Symbol | 0.7012 | 0.2988 | 9: 10, 3; 10: 9, 2; 12: 13, 4; 14: 12, 3; 18: 18, 6; 24: 23, 8 |
| Times | 0.75 | 0.25 | 9: 8, 2; 10: 9, 2; 14: 12, 3 |

Bold, italic, condensed and extended text reaches as far as plain text. The core has these numbers in one place for every shell (`ffi/src/classic.rs`).

### The nine fonts' heights on other computers

The computer's fonts would make lines another height than WriteNow's. Times in 24 points has lines of 24 in WriteNow; with the measures that browsers take from the Times New Roman of Windows it has 26, and with the Times of macOS 28 in Chrome and Safari there. So WriteThen has the ascent and descent of the nine fonts of L19 in every size, as in the table above, and asks the shell only for those of other fonts. It makes no difference whether Fractional Widths is on. The letters still are the other font's: one that reaches further, as a capital with an accent does, is drawn beyond its line, over the space of the line above, and nothing of it is cut off.

What that is worth was measured with old documents, each text once, with WriteNow's widths and the heights that the shells had before: 32 of WriteNow, which hold the heights of their text as WriteNow had them, with 13,470 lines and 301 pages that begin within the text, and 245 of MacWrite, with 27,900 lines and 635 such pages, compared with WriteNow's own measures. (With these the core gives 1,320 of the 1,383 heights that the documents of WriteNow hold; nearly all others are of text that WriteNow had laid out only in part when it saved.) As built all of these are 0.

| Fonts and program | WriteNow's documents: lines of another height, in a hundred | pages that begin elsewhere | MacWrite's: lines | pages |
|---|---|---|---|---|
| macOS, the application, and Firefox there | 5 | 70 of 301 | 21 | 124 of 635 |
| macOS, Chrome and Safari | 12 | 105 | 38 | 206 |
| Windows' fonts, Chrome | 38 | 132 | 34 | 200 |
| Linux' free fonts, Chrome | 40 | 136 | 78 | 424 |
| Linux' free fonts, WebKit | 37 | 124 | 19 | 134 |

Lines still end elsewhere, as the other fonts' widths are only near. With those widths as well, and the heights as built, each of the 22 documents of WriteNow with more than one page has as many pages as in WriteNow on every system; before, 1 to 6 of them had not. Of the 182 of MacWrite 9 to 11 have another number, before 12 to 54.

Documents of Word and RTF files that name one of these fonts get the same heights, as they get the same widths, so that a document is as long after it was saved in another format. Word itself has its computer's font there. How many pages a file says that it had is all there is to compare with, and hardly any but old RTF files name these fonts much: in 56 files the number of pages was 5.5 in a hundred off on average with the heights of Windows' fonts, and with these it is 5.3. Text in Courier came nearer (20 files, one further off), text in Times went further off (4 files, 2 nearer), as Word sets Times New Roman in lines of 1.15 times the size.

### Heights that vary

One height is fickle (L17 heights, spaces). Where a line ends at a space of another font and size than the word before it, WriteNow sometimes gives the line the height of the word's font at the space's size: "alpha bravo charlie" in Geneva 12 with a space in Times 24 after it gets the ascent of Geneva 24, 22 pixels, not that of Times 24, 18. It did so only where the document had text in that font, size and style as well, and not always then: in 14 of the 28 such lines of spaces. WriteThen always uses the space's own font.

The Return can do the same (FW2, twice). A paragraph's last line counts its Return's font, and as L17's documents have it that is a font like any other. But a line of New York 14, which has a descent of 3 pixels, had 4 below its baseline when its Return was in Geneva 12, 5 when it was in Times 12, and 3 when it was in Geneva 9; New York 18, Geneva 14, Times 9, 12 and 14, Palatino 14 and Helvetica 18 had with each of these Returns what WriteThen gives them. Lines of Monaco have it too (FW1, in its first form, once). WriteThen always gives New York 14 its 3.

## Left out

- Where leaders stand in a window that is scrolled sideways, and in the Header/Footer and Footnote views: at most some pixels to the side, in a row of the same signs. WriteThen counts from the paper's edge there too.
- Whether a picture between italic and plain text keeps the italic text's room: a pixel or two.
- A missing character in a TrueType size, and how the widths of sizes above 24 points without a bitmap font, where hdmx has no entry, are rounded: they are matters of an old Mac's fonts.
- Whether WriteNow uses printer metrics anywhere (it has a LaserWriter 8 chosen in the lab): there is no old printer to ask.
