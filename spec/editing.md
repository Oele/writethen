# Editing

What typing and deleting do to formats and rulers. Experiment E1 builds small documents with the keyboard and saves them as WriteNow documents and as RTF. It was run twice: the second time with the join and split variants corrected (see "Leaving the ruler") and three variants added; the variants both runs share gave the same documents. The core's `session` tests replay E1's logged actions and compare text, alignment and character formats with the documents WriteNow saved (all 11 agree).

## The format typed text gets

| Variant | What was done | Result |
|---|---|---|
| afterbold | "Alpha **bravo** charlie.", "X" typed right after "bravo" | "**bravoX**": the X is bold |
| beforebold | the same, "Y" typed right before "bravo" | "Alpha Y**bravo**": the Y is plain |
| firstbold | "**bravo** charlie.", "W" typed at the very start of the paragraph | "**Wbravo**": the W is bold |
| replace | "bravo" selected (Shift-Option-Left from its end) and replaced by "Z" | "Alpha **Z** charlie.": the Z is bold |
| emptied | "Alpha **bravo**" all selected, deleted, then "Z" typed | "Z" plain |
| mixed | " **bravo**" (a plain space, then bold) selected and replaced by "Z" | "AlphaZ charlie.": the Z is plain |

Typed text takes the format of the character before the insertion point, or at the start of a paragraph the format of its first character. Text typed over a selection takes the format of the first selected character; so does text typed after everything was deleted.

## Font, Size and Style menus

Experiment E3 (each variant run once) types "Alpha bravo charlie.", double-clicks "bravo" and chooses one menu item or key, or types "Alpha ", chooses the item at the insertion point and types "bravo". It photographs the Edit menu and saves the document. The core's `session` tests replay all its logs and compare every run's full format and every ruler with the saved documents (E3 and E4: 32 logs agree).

| Variant | Command on "bravo" | Result | Edit menu |
|---|---|---|---|
| fontsel | Font ▸ Times | Times 12 | Undo Font Change |
| sizesel | Size ▸ 18 Point | Geneva 18 | Undo Size Change |
| larger, larger3 | ⌘K once, three times | 13, 15 point: one point more each time, not the next size in the menu | Undo Size Change |
| smaller, smaller9 | ⌘J; 9 Point then ⌘J | 11 point; 8 point | Undo Size Change |
| largermixed | "bravo" 18 point, then Select All and ⌘K | 13, 19, 13: every character one point larger | Undo Size Change |
| outline, shadow, condense, extend, strike | the Style menu item | that style | Undo Style Change |
| outline2 | Outline twice | plain again | Undo Style Change |
| dunder, dotted | Style ▸ Underline ▸ Double, Dotted | that underline | Undo Style Change |
| red | Style ▸ Color, row 2, column 3 | colour `aa0000` | Undo Style Change |
| plain | Times, 18 Point, ⌘B and red, then Select All and ⌘T | "bravo" stays Times 18 red, only bold goes | Undo Style Change |

At an insertion point each of these sets the format of the text typed next (fontcaret, sizecaret, largercaret, colorcaret): "bravo" was Times 12, Geneva 18, Geneva 13 and red.

## Copy and paste of formats

Experiment E4, two runs of different variants, each variant once. Custom ▸ Copy Font-Size-Style (⌘3) on "bravo" in Times 18 bold, then Paste Font-Size-Style (⌘4) on a double-clicked "Alpha", made "Alpha" Times 18 bold; the Edit menu then offered "Undo Paste Font-Size-Style" (copyfss). At an insertion point, ⌘4 sets the format of the text typed next: "X" typed at the start of the paragraph after it was Times 18 bold, where typed text would otherwise take the first character's Geneva 12 (fsscaret2). In fsscaret, "charlie" typed after "bravo" was Times 18 bold too, as text typed there is anyway.

Copy Ruler (⌘1) and Paste Ruler (⌘2): "Alpha" was centred with the ruler, a click left the ruler, ⌘1 copied, a click went to the next paragraph, and ⌘2 pasted (copyruler, rulerundo, ruler4, ruler5). The Edit menu offered "Undo Paste Ruler", and after ⌘Z "Redo Paste Ruler". The ruler went to the first paragraph, not the second: leaving the ruler had scrolled the window to the top of the page (see "Leaving the ruler"), so that the clicks meant for the second paragraph fell above the text. After Paste Ruler the paragraph it went to is selected whole, its mark included: "#" typed next replaced "Alpha" and its mark, leaving "#Bravo". After ⌘1 the ruler was not active (ruler5's screen).

## Change Case

Edit ▸ Change Case… (⇧⌘W) offers Capitalize Words, Lowercase and Uppercase (the default button). E4 (each once) typed "alpha BRAVO charlie-delta o'neil 3d mcdonald" (Smart Quotes made the apostrophe ’), selected all and chose each:

| Button | Result |
|---|---|
| Uppercase | ALPHA BRAVO CHARLIE-DELTA O’NEIL 3D MCDONALD |
| Lowercase | alpha bravo charlie-delta o’neil 3d mcdonald |
| Capitalize Words | Alpha BRAVO Charlie-Delta O’neil 3d Mcdonald |

Capitalize Words makes the first letter of each word a capital and leaves the others as they were; a word starts after a hyphen, but not after an apostrophe, and "3d" keeps its small d. The Edit menu then offers "Undo Change Case".

## Paragraphs

- Return in the middle of a centred paragraph gives two centred paragraphs (split, both runs).
- Joining a centred "Alpha bravo." and a right-aligned "Charlie delta." by deleting the mark between them, with Delete at the start of the second or forward delete at the end of the first, gives one centred paragraph: the first paragraph's ruler stays (joinback, joinfwd, second run).
- When the first paragraph is empty, its mark deleted the same two ways, the second paragraph's ruler stays (the first run, whose insertion point was not where the experiment meant it to be).

## Leaving the ruler

With the ruler active (spec/ruler.md), a click in the text makes the ruler inactive and does nothing else: the insertion point is then at the start of the paragraph the ruler applied to, not where the click was. The window then shows the top of the page: in a new document the first line, which was 64 pixels from the screen's top, moves down to 149, below the 85 points of page above the text (E1 and E4 screens). A second click puts it where it was clicked. In the first run, three variants (joinback, joinfwd, split) relied on one click, and text typed next went to the start of the paragraph; in the second, ruler1 (one click, then "#") gives "#Alpha bravo." and ruler2 (two clicks) "Alpha bravo.#".

## Undo

Experiment E2 (each variant run once) makes a small edit, photographs the Edit menu, presses ⌘Z, saves the text, then types "#" to show where the insertion point or selection was, and saves again. The core replays all 12 logs and gets WriteNow's text.

Undo has one level. Its menu item names the last step ("Undo Typing", "Undo Style Change", "Undo Cut", "Undo Paste"); after ⌘Z it reads "Redo …", and ⌘Z again puts the step back.

| Variant | Before ⌘Z | After ⌘Z | "#" typed then |
|---|---|---|---|
| typing | "Alpha bravo." typed | empty | `#` |
| typing2 | "Alpha", ←, "X" | `Alpha` | `Alph#a`: only the X was undone |
| redo | "Alpha", ⌘Z | `Alpha` (redone) | `Alpha#` |
| back | "Alpha bravo", Delete ×3 | empty | `#` |
| typeback | "Alpha bravo", Delete ×3, "XY" | empty | `#` |
| return | "Alpha", Return, "bravo" | empty | `#` |
| click | "Alpha bravo", a click at the line's start | empty | `#` |
| twice | "Alpha", a click at its start, "X", ⌘Z | `XAlpha` (redone) | `X#Alpha` |
| bold | "Alpha bravo.", Select All, ⌘B | `Alpha bravo.`, plain (RTF) | `#`: all was selected |
| cut | "bravo" double-clicked and cut | `Alpha bravo charlie.` | `Alpha # charlie.`: "bravo" selected |
| replace | "bravo" double-clicked, "Z" typed | `Alpha bravo charlie.` | `Alpha # charlie.`: "bravo" selected |
| paste | "Alpha" copied, pasted at the end | `Alpha bravo.` | `Alpha bravo.#` |

- Typed characters, Return, Delete and forward delete make one Typing step, until the insertion point is moved (by a key or a click) or another command runs; the next character typed then starts a new step. Moving the insertion point does not take the step away: ⌘Z after a click still undoes the typing before it.
- Undo puts back the text and the selection as they were before the step: the insertion point where the typing started, the cut or replaced text selected, the selection a Style command applied to. Redo puts back the text and selection as they were after it: the insertion point after the typing.

## Headers, footers and footnotes

Experiments V2c, V2d, V3 and V4 (each variant once) made headers, footers and footnotes with the Format menu, edited them in the Header/Footer and Footnote views (spec/screen.md) and saved the documents. V4 logged its actions: the core's session replays all nine of its logs to the same stories, formats and header heights.

- Insert New Header (⇧⌘H) and Insert New Footer (⇧⌘F) put a marker at the insertion point in the main text and add a header (or footer) of four empty paragraphs in Header (or Footer) Style; the window switches to Header/Footer View with the insertion point in the new header's last paragraph, or the new footer's first.
- Insert New Footnote (⇧⌘N) puts a reference at the insertion point, raised and in 10 point (Geneva 10 Superscript in V3, after Geneva 12 text), and adds a note of one paragraph: its number, raised and in 9 point, then the insertion point, where typed text is 10 point and not raised. The window switches to Footnote View.
- In those views the stories shown one below the other are one text to the arrow keys: ↑ on a note's line went to the line above it in the note before, at the same horizontal position, and ↑ from a footer's first line to its header's last. ↑ on the view's first line goes to the start of the first story, as in the main text (spec/keyboard.md), before a note's number. A click puts the insertion point in the story clicked.
- A header grows to hold its text: with six lines of Geneva 12 (96 points) the header height (0x120) became 97 points, one more than the lines, as the default 65 is for four, and the main text moved down on every page by as much. Set Header/Footer Height (Page Setup, 0x132) was off, as in a new document. Whether a header also shrinks, and how the footer grows, is not yet tested.
- Document View brings back the main text with the insertion point after the marker or reference just made. Text typed there takes the format of the text before the reference, not the reference's raised 10 point (four V4 variants).
- Deleting a marker or a footnote reference from the main text first asks, with a stop alert, "This operation will delete a header, footer, or footnote marker." (Cancel and OK, OK the default). OK deletes it with its header, footer or note; the following notes are numbered one lower. Cancel (⌘.) leaves everything as it was. Select All and Delete over a header marker deleted the header with the text (V4 hfdelete).

## Open questions

- Which ruler stays when a selection from the start of a filled paragraph into the next one is deleted (the core keeps the last paragraph's, as for an empty first paragraph).
- Formats of pasted text, and of text typed after a Style command at an insertion point that then moves.
- Which other commands are steps (ruler changes, Font and Size, Clear, Find/Replace), whether Copy or a Style command at an insertion point ends a Typing step, and what Undo says after Select All.
