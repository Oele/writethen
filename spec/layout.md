# Layout: breaking lines

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, default ruler (text from 1" to 7.5", 468 pixels). Experiment L1 types one paragraph of fixed text in one font, size or style and saves it as "Text with line breaks", which ends every line with a carriage return. Each variant ran once. WriteThen's line breaker (`core/src/layout.rs`) is checked against these files by a lab test.

## Widths

On screen, WriteNow measures text with the screen fonts: at 72 pixels to the inch, each character is as wide as the System's bitmap font of that family and size says, with no fractional widths and no space between characters. In all 13 L1 documents every line breaks exactly where those widths predict: Geneva 9, 10, 12, 14 and 24; Times, Courier, Helvetica, New York and Palatino 12; Geneva 12 bold and italic; and a word longer than a line.

- Bold drawn from the plain bitmap font (Geneva has no bold bitmap) is one pixel wider per character.
- Italic is as wide as plain.

The widths are lab data read from the System's fonts (`harness/fontmetrics`) and never go into this repository. What WriteThen will measure with, given that it cannot ship Apple's fonts, is open (see the plan).

## Where a line breaks

- A line takes as many words as fit in the width between the paragraph's margins (the first line from the first-line indent).
- The spaces after the last word stay on the line and may stick out past the right margin; the next line starts with the next word.
- A line may also break after a hyphen inside a word ("well-" / "known" in Geneva 14 and in Geneva 12 bold, "razorback-" / "jumping" in Geneva 12).
- A word longer than a whole line goes to a line of its own and is broken after the last character that fits: "Start " stays alone on the first line, then 66 of the 90 x's (462 pixels; a 67th would make 469), then the rest of the word and the text after it.

## Open questions

- Sizes without a bitmap font, drawn from TrueType outlines (Geneva 11, Times 13); outline, shadow, condense and extend; fonts whose family record gives other style extras (Times bold).
- Soft hyphens, tabs, justified text, an en dash or a slash as break points.
- Whether WriteNow uses printer metrics anywhere (it has a LaserWriter 8 chosen in the lab).
