# Ruler

Observed in WriteNow 4.0.2 on System 7.5.5, untitled document, default settings. Positions are in inches on the ruler (0 = left edge of the page; the default left page margin puts the text at 1"). On screen, 72 pixels are one inch.

## Layout

- The ruler sits above the document window. Inactive, it shows only the scale and the markers: the left-margin marker and first-line-indent marker together at 1", left tabs at 1.5", 2" and 6", and the right-margin marker at 7.5".
- The left-margin marker is an upward triangle; the first-line-indent marker is a small mark directly below it. (R1)

## Activation

- The first click on the ruler does not change anything: it activates the ruler and selects the paragraphs a ruler change would affect (with a caret in a paragraph: that paragraph). The ruler then grows a second row with the alignment buttons, the four tab wells, the line-spacing buttons, the line-spacing value and the Fixed/Flexible switch, and the Format, Custom, Font, Size and Style menus are disabled. (R1)
- A drag only changes the ruler once it is active. (R1)
- Inactive, the ruler is only its scale: a click at y 53, where the active ruler has its alignment buttons, falls on the window's title bar and does nothing (ST4 addruler, twice). The core takes clicks from y 41 down as the title bar's.
- A selection that ends at a paragraph's start, as a triple-click's does, does not bring that paragraph under the ruler: after a triple-click in the first of two paragraphs, the right-alignment button changed only the first (ST4b addruler).

## Markers

- Dragging the first-line-indent marker moves only that marker. (R1)
- Dragging the left-margin marker moves the first-line-indent marker along with it. (R1)

## Changing several paragraphs at once

With several paragraphs selected, the ruler shows the settings of the first one. Experiment R1 selects three paragraphs with left indents A = 0", B = 1", C = 0" (relative to the page margin) and drags the left-margin marker from 0" to 0.5":

| Modifier held during the drag | A | B | C |
|---|---:|---:|---:|
| none | 0.5" | 0.5" | 0.5" |
| Shift | 0.5" | 1" | 0.5" |
| Command | 0.5" | 1.5" | 0.5" |

- **No modifier:** the new value is applied to every selected paragraph.
- **Shift:** only paragraphs whose formatting is identical to the first paragraph change.
- **Command:** every selected paragraph moves by the same distance, keeping their relative indents.

Run five times (three times on the first lab image, twice after its printer changed), identical results. The core implements this in `core/src/ruler.rs`, with R1 as its test.

## Open questions

- With Shift: does "identical" compare all paragraph properties (tabs, alignment, line spacing, first-line indent) or only the margin being dragged?
- With Command: what happens when a relative move would push a paragraph past the other margin or off the page?
- Shift and Command together.
- Option ("continuous movements", per the quick reference card) and the snapping increments without it.
- Undo after a multi-paragraph ruler change: one step or one per paragraph?
- After the change in R1 the text is drawn about 80 px lower in the window than before. Why?

## Experiments

- R1: [experiments/R1-ruler-modifiers.sh](../experiments/R1-ruler-modifiers.sh)
