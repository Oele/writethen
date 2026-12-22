# Layout: breaking lines

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, default ruler (text from 1" to 7.5", 468 pixels; tab stops at 1.5", 2" and 6"). The experiments type a paragraph and save it as "Text with line breaks", which ends every line with a carriage return, so WriteNow's own line breaks can be compared exactly. Each variant ran once.

- L1: one paragraph of fixed text in 13 fonts, sizes and styles.
- L2: 14 documents for soft hyphens, tabs, justified text, sizes without a bitmap font, the other styles, and bold in fonts that have a TrueType bold.
- L3: 10 texts made, from the fonts' widths, so that one question decides where the first line ends.

WriteThen's line breaker (`core/src/layout.rs`) lays out each of these documents with the lab's font widths and is tested against WriteNow's lines: all 37 agree.

## Widths

On screen, WriteNow measures text with the screen fonts at 72 pixels to the inch, in whole pixels, with no space added between characters.

- A size that has a bitmap font is measured with the bitmap font's widths (L1: Geneva 9, 10, 12, 14 and 24; Times, Courier, Helvetica, New York and Palatino 12).
- A size that has none is measured with the TrueType font's device widths for that size, from its hdmx table (L2: Geneva 11, Times 13).
- A style is drawn from the plain bitmap font when there is no bitmap of that style at that size, even when there is a TrueType font of that style: Times 12 bold and Helvetica 12 bold are measured as the plain bitmap plus one pixel per character, not with Times Bold or Helvetica Bold.
- Styles drawn from the plain font change each character's width by: bold +1, outline +1, shadow +2, condense −1, extend +1 (Geneva 12 in L1 and L2). Italic and underline add nothing. Each of these values is the only one that gives WriteNow's lines: one more or one less changes the lines of that document.

The widths are lab data read from the System's fonts (`harness/fontmetrics`) and never go into this repository. What WriteThen will measure with, given that it cannot ship Apple's fonts, is open (see the plan).

## Where a line breaks

- A line takes as many words as fit between the paragraph's indents; the first line starts at the first-line indent.
- Text may end exactly on the right margin: a line whose last word ends at 468 pixels keeps it; at 469 the word goes to the next line (L3).
- The spaces after the last word stay on the line and may stick out past the right margin; the next line starts with the next word (L3: six spaces, of which the first five cross the margin).
- A line may also break after a hyphen inside a word ("well-" / "known" in Geneva 14 and in Geneva 12 bold, "razorback-" / "jumping" in Geneva 12) and after an em dash (L3: "alpha—" / "bravo").
- It does not break after an en dash or a slash, nor at a non-breaking space (⌥space): in L3, "alpha–bravo", "alpha/bravo" and "alpha bravo" each went to the next line whole, although the text up to and including the en dash, slash or space fitted. (The slash variant ran twice: the first time some typed characters were lost and the slash never reached the margin.)
- A word longer than a whole line goes to a line of its own and is broken after the last character that fits: "Start " stays alone on the first line, then 66 of the 90 x's (462 pixels; a 67th would make 469), then the rest of the word and the text after it.
- Justified text breaks into the same lines as left-aligned text (L2, Geneva 12).

### Soft hyphens

A soft hyphen (⌘-) is a break opportunity. Where a line ends at one, WriteNow draws a hyphen there; elsewhere it is invisible and takes no room (L2, Geneva 12 and 14: "su" / "percalifragilisticexpialidocious", "supercali-" / "fragilisticexpialidocious"). The hyphen must fit too: in L3, "in-com-pre-hen-si-ble" broke as "in-" / "comprehensible" where "incom" fitted but "incom-" did not. "Text with line breaks" leaves soft hyphens out, also at a line end.

### Tabs

A tab moves to the first tab stop right of where the text has reached; a stop exactly where the text ends does not count (L3: after a word ending on the 1.5" stop, the tab went to 2"). When no stop is left before the right margin, the line ends before the tab: the tab starts the next line and moves to the first stop there (L2, two documents of words and tabs). There are no implicit stops after the last one: after the 6" stop a tab always went to the next line, though 7" would have fit.

A tab that does fit is no break opportunity: in L3, "Alpha⇥Bravo⇥Charlie⇥supercalifragilistic" broke inside the long word, after the last character that fitted, as a word longer than the line does.

## Line heights

Every WriteNow document records the height in pixels of its text, as WriteNow laid it out on screen (spec/file-format.md, index blocks). With a paragraph's line spacing flexible (16 points in a new document), a line is as tall as that spacing, or as the highest ascent plus the lowest descent of the fonts on it when that is more: Geneva 12 and every 9 to 13-point font in the lab gave 16 pixels a line, Geneva 14 gave 18 (ascent 14, descent 4), Geneva 24 gave 28 (22 and 6). Outline adds a pixel to the height (17 for Geneva 12) and shadow two (18). For all 37 L1 to L3 documents this rule gives the recorded height.

Where the baseline sits in a line taller than its text, and lines with mixed sizes, raised or lowered text and other spacings, are experiment L4.

## Open questions

- A tab after a space: whether the text after it can go to the next line from that space.
- Centre, right and decimal tabs.
- Other punctuation as break opportunities (an opening parenthesis, a question mark followed by a letter).
- Fonts whose family record gives other style extras than the defaults at larger sizes: Times and Helvetica give bold 341/4096 of an em, which is one pixel at 12 points.
- A missing character in a TrueType size; sizes above 24 points without a bitmap font, where hdmx has no entry.
- Whether WriteNow uses printer metrics anywhere (it has a LaserWriter 8 chosen in the lab).
