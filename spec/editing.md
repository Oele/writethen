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

Seven more were run from a fresh boot each, once. ⌘T takes Strike Thru off and leaves Superscript (plainup). Double underline chosen twice is plain again (dunder2). ⌘J makes nothing smaller than 4 points (smallest, from 9 points, ten times). Of a selection with bold and plain text the first character decides what ⌘B does: "Alpha " plain and "bravo" bold become all bold, the other way round all plain (mixbold, mixboldback), and ⌘U does the same (mixunder, mixunderback).

## Copy and paste of formats

Experiment E4, two runs of different variants, each variant once. Custom ▸ Copy Font-Size-Style (⌘3) on "bravo" in Times 18 bold, then Paste Font-Size-Style (⌘4) on a double-clicked "Alpha", made "Alpha" Times 18 bold; the Edit menu then offered "Undo Paste Font-Size-Style" (copyfss). At an insertion point, ⌘4 sets the format of the text typed next: "X" typed at the start of the paragraph after it was Times 18 bold, where typed text would otherwise take the first character's Geneva 12 (fsscaret2). In fsscaret, "charlie" typed after "bravo" was Times 18 bold too, as text typed there is anyway. The colour comes along, red onto black and black onto red (copyfssred, copyfssonred), and so does Superscript: put on with it, and taken off by text without it (copyfssup, copyfssonup). Each once.

Copy Ruler (⌘1) and Paste Ruler (⌘2): "Alpha" was centred with the ruler, a click left the ruler, ⌘1 copied, a click went to the next paragraph, and ⌘2 pasted (copyruler, rulerundo, ruler4, ruler5). The Edit menu offered "Undo Paste Ruler", and after ⌘Z "Redo Paste Ruler". The ruler went to the first paragraph, not the second: leaving the ruler had scrolled the window to the top of the page (see "Leaving the ruler"), so that the clicks meant for the second paragraph fell above the text. After Paste Ruler the paragraph it went to is selected whole, its mark included: "#" typed next replaced "Alpha" and its mark, leaving "#Bravo". The paragraph keeps its style (T21 pasteline, twice). After ⌘1 the ruler was not active (ruler5's screen).

## Spaces round words

E9 (28 variants, once each) typed "Alpha bravo charlie.", selected a word, cut, copied or deleted it, pasted it somewhere and typed "#". The core replays all of them. T11 double and T12 paste (tables) agree.

- Words selected by a double click, or by a drag after one, count as words; the same letters selected by a drag do not, and are cut and pasted as they are (cutdragged, dragged, draggedspace, part).
- Cut and Delete take the space before the words along: `Alpha# charlie.` and `Alpha bravo#.` (cut, delete, cutlast); at the start of the paragraph, and wherever else no space stands before them, the one after them: `#bravo charlie.`, `(#echo)`, `“#echo”`, `x/#echo` (cutfirst, cutbracket, cutquote, cutslash). Typing over them takes none (E2 replace).
- Paste puts a space before the words, unless there is one, or the paragraph starts there, or an opening bracket, ( or [, stands before it (but not a quotation mark or <: `“ bravo#`, `< bravo#`); and one after them when a letter follows. The insertion point then stands after that space: `bravo #Alpha bravo charlie.`, `Alpha bravo cha bravo #rlie.`, `Alpha bravo# bravo charlie.`, `Alpha bravo charlie. bravo#`, `… charlie. (bravo#`, `… charlie. x- bravo#` (before, middle, after, end, bracket, pastesquare, pastequote, pasteless, dash). Pasted over a double-clicked word it added none, both spaces being there (over).
- Assumed: { as the other brackets, digits as letters, and the added space's format, that of the text before it.

## Pasting paragraphs

E10 (28 variants, once each, opartmid and oallmid twice) copied text with rulers and styles of its own and pasted it in the same document or in another one, then typed "#". The core replays all of them.

- A piece of one paragraph, without its mark, goes on in the paragraph it is pasted in, with that one's ruler and paragraph style. Its characters change with the style: what they had from the old one they get from the new one. "Source" of 18 points from a style became Geneva 12 in Body Style (ostyled), "Alpha" of 18 points 12 in Header Style (usualword), "Bravo" of 12 points 18 in Paragraph Style-1 (wordup).
- Of more than one paragraph, all after the first come with their own ruler and style. The text after the insertion point goes on in the last one and takes its ruler and style, its characters as above: "yankee" became Geneva 18 in Paragraph Style-1 (okeyedmid), "ta four" centred (indented).
- The first of them joins the text before the insertion point, with that paragraph's ruler and style (part, all, indented, okeyedmid, ousualmid). At the start of a paragraph it keeps its own (two, triple, oall, okeyed, ousual, opartmid, oallmid).
- Text that ends with a paragraph's mark, as after a triple click, leaves the rest of the paragraph it is pasted in as it was: "Bravo two", centred, pasted in "Echo five" gave "EcBravo two" and "#ho five", both left-aligned (triplemid), and at its end "Echo fiveBravo two" and an empty paragraph, both left-aligned (tripleend). In an empty paragraph at the end of the document the empty paragraph after it takes the ruler of the pasted one (otriple); in one before "Bravo two" it stays as it was (tripleempty).
- What was pasted from a paragraph's start to the end of the text, a header or a note leaves the first paragraph's ruler there: "x" typed over it stands where the first one stood (PA1 over-all, over-tail, intable-head).
- Deleted or cut to the end of the text, the empty paragraph that is left takes the ruler of the paragraph before it (TH1 gone-rest, gone-resthead, gone-last, gone-lastcut), with ⌘A that of the first (gone-plain, gone, and gone-main with a table in the text). Backspace letter by letter leaves the paragraph its own (gone-lastword). Each of these once, in the main text or a header, with paragraphs aligned each in its own way.
- Page breaks come along (broken); Keep on Same Page does not, and the paragraph pasted in keeps its own setting (kept).
- Pasted in another document, the styles the text uses, those it names in passing included (ostyled), are added to that document's (ostyled, okeyed, ousual, ochars). One with a name that is there already takes the definition there: text of 18 points in Paragraph Style-1 became 14 points (oclash). This is as with Import Styles and Insert Document/Graphic… below. A style that comes along with a key that one here has loses it: Uno kept its ⌘5, and One, which was pasted, had None (ST13 pastekey, twice), and so it is with Insert Document/Graphic… (insertkey, twice).

Between the main text and headers, footers and notes (PA1, each variant once, with E10's documents and small ones of its own; the core replays them):

- Paragraphs keep their rulers and styles as between two places in the text (rulers-head, rulers-note, part-…, usual-…). At the start of a note, after its number, the first of several paragraphs keeps its characters but takes the note's ruler (rulers-note, usual-note), and a piece of one paragraph takes the note's 10 points (mark-note).
- Page breaks and column breaks do not come along: the text after them starts a paragraph (break-head, break-note, break-cell, column-…). Page numbers, dates and soft hyphens do (mark-head, mark-note).
- A table's cell gives all the paragraphs its own ruler and style, tab stops and alignment included (rulers-cell, usual-cell, part-cell). More exactly, the ruler as the style has it: [tables.md](tables.md), "Pasting in a cell".
- In another document the footnote, header or footer comes along with the text (note-new, head-new), and a table with its lines (table-new). WriteThen makes its rows as high as its text needs in the styles there, as for Insert Document/Graphic…; what WriteNow does with a Table Style that is larger there was not tried.
- Text with a footnote, a header or a footer is refused, also when it is in a table's cell: a stop alert says "Text containing header, footer, or footnote definitions cannot be inserted in views other than Document View.", and nothing is pasted (note-head, note-foot, note-note, head-head, head-note, tablenote-head). In a cell of the main text it goes in (head-cell).
- All of a note with its number, pasted into another note, brings the number along as a second one (notenum-note).

## Change Case

Edit ▸ Change Case… (⇧⌘W) offers Capitalize Words, Lowercase and Uppercase (the default button). E4 (each once) typed "alpha BRAVO charlie-delta o'neil 3d mcdonald" (Smart Quotes made the apostrophe ’), selected all and chose each:

| Button | Result |
|---|---|
| Uppercase | ALPHA BRAVO CHARLIE-DELTA O’NEIL 3D MCDONALD |
| Lowercase | alpha bravo charlie-delta o’neil 3d mcdonald |
| Capitalize Words | Alpha BRAVO Charlie-Delta O’neil 3d Mcdonald |

Capitalize Words makes the first letter of each word a capital and leaves the others as they were; a word starts after a hyphen, but not after an apostrophe, and "3d" keeps its small d. WriteThen changes the letters that Mac OS Roman lacks as well (ł, ж). A letter that has only its other form there stays, µ and Ω before all, unless it stands beside such a letter, as π does in a Greek word. The Edit menu then offers "Undo Change Case".

## Paragraphs

- Return in the middle of a centred paragraph gives two centred paragraphs (split, both runs).
- Joining a centred "Alpha bravo." and a right-aligned "Charlie delta." by deleting the mark between them, with Delete at the start of the second or forward delete at the end of the first, gives one centred paragraph: the first paragraph's ruler stays (joinback, joinfwd, second run).
- When the first paragraph is empty, its mark deleted the same two ways, the second paragraph's ruler stays (the first run, whose insertion point was not where the experiment meant it to be).
- The same goes for paragraphs selected from their start with their marks and deleted or typed over: the text after them keeps its own ruler, style and Keep on Same Page (ST10 first, firsttwo; MK5 keep, keeptwo; MK6 keepown, keepnext; each once). A page break before the first one stays, and one before the text after them goes: with "Bravo" at the top of page 2 deleted, "Charlie" starts page 2 (MK6 breakown, breakalone), and with "Alpha" deleted, "Bravo" goes to page 1 (breaknext).

## Leaving the ruler

With the ruler active (spec/ruler.md), a click in the text makes the ruler inactive and does nothing else: the insertion point is then at the start of the paragraph the ruler applied to, not where the click was. The window then shows the top of the page: in a new document the first line, which was 64 pixels from the screen's top, moves down to 149, below the 85 points of page above the text (E1 and E4 screens). A second click puts it where it was clicked. In the first run, three variants (joinback, joinfwd, split) relied on one click, and text typed next went to the start of the paragraph; in the second, ruler1 (one click, then "#") gives "#Alpha bravo." and ruler2 (two clicks) "Alpha bravo.#".

## Character styles

Experiment CS1 (two runs; each variant once) made and applied character styles from Custom ▸ Character Styles and saved the documents; the core's session replays its five logs to the same text, formats, character styles and style sheet.

- New… opens the Character Style dialog (spec/dialogs.md) with the name Character Style-1. OK makes the style from the first selected character's format ("bravo" in Geneva 18 bold), based on no style, gives it to the selected text and leaves the selection as it was (the selection WriteNow saved in cnew).
- Choosing a character style gives the selected characters all of its format ("charlie", Geneva 12, became Geneva 18 bold); choosing No Character Style gives them their paragraph style's character format ("bravo" went back to Geneva 12 plain) and no character style. The selection stays.
- No Character Style takes away only what the character style gave: italic or 24 points given by hand afterwards stay (ST7 thand, ohand, osize), and a word made bold by hand, in no character style, stays bold (nostyle).
- Text typed after text in a character style has that style and its format (ctype: "X" typed after "bravo").
- A paragraph style chosen afterwards leaves the text in a character style as it is: under Header Style, "bravo" kept Geneva 18 bold and Character Style-1, while the rest of the paragraph became plain Geneva 12 (cthenpara). What was changed in it by hand goes (ST7 opara, tpara).
- A character style whose Affects boxes leave out an attribute leaves it as it is in the text (ST8, each variant once): a bold style without Size made an italic 24-point word bold and not italic, still 24 points (nosize); one of 18 points without Style left it italic (nostyle); one without any left it as it was, in the style (nochars). In the text such an attribute is the paragraph style's. Checking the Size box later left the 24 points, given by hand (editbox).
- A transparent character style (spec/dialogs.md) turns no style off (ST7, each variant once). Given to italic words, a transparent bold style made them bold italic (tbold, tselect), a transparent outline style left a dashed underline on (tunder). The styles of the character style the text had before go first: italic from Character Style-1 did not stay under a transparent Character Style-2 (tover). Text in a transparent style has its paragraph style's styles too: with Body Style made italic it became italic (tbody), and under a plain paragraph style only the character style's bold was left (tpara).

- Plain Text (⌘T) does not take a character style away: "bravo" in bold 18 points, made a style that way, lost the bold and stayed 18 points and in the style, and so did what was typed after it (US3 plain, plainlocal, plaintyped, each once).
- The name New… proposes is the first number that is free: Paragraph Style-3 with 1 and 2 there, Paragraph Style-1 again after that one was deleted, and Character Style-3 the same way (US3 taken and takenchar, once each, takengap twice; in its first run a click went missing). The core replays all six.

ST7 and ST8 were logged as well (24 and 29 variants): the core replays them to the same text, footnotes, formats, rulers and style sheets.

## Editing and deleting styles

Experiments ES1 (three variants), ES2 (seven), ES3 (four) and ES4 (twelve), each variant once, used Custom ▸ Edit/Delete Style… (spec/dialogs.md) and saved the documents. All logged their actions: the core's session replays them to the same text, formats and style sheet (ES2 editheader aside, below).

- Editing a style changes all text in it at once: Body Style made 18 point made the whole text 18 point, Body Style made Times made it Times, and the ruler's centre button in Body Style's dialog centred every paragraph (ES1, ES2). What was changed by hand stays: a bold word stayed bold, and a word made 14 point stayed 14 point while the rest became 18 (editlocal).
- The styles based on the edited one follow it in what they do not set themselves: with Body Style made 18 point, text in Header Style became 18 point too (ES1 editbase). What a style does set itself stays also where its base had the same: Two of 18 points with its Size box checked, based on One of 18 points, stayed 18 when One became 14 (ST13 setsame, twice).
- A style based on another changes only in the attributes its Affects boxes check (ES3): Header Style kept 12 points after Size ▸ 18 in its dialog (ES2 editheader, ES3 hsize, hsizetwice), and so did Table Style (tsize); Header Style became right-aligned with the ruler (hright). Checking the Size box first let Size ▸ 18 change it (ES4 size18), and clearing Alignment gave Header Style Body Style's left alignment (ES4 align).
- With "Preserve … after Editing Custom Style" off in WriteNow Preferences… nothing changed by hand stays (PR1, twelve variants, each once; the core replays them). Edit…'s OK then gives the text of the style, and that of the styles based on it, the style's characters and ruler: with Body Style made 18 point a bold word and a 14-point one became as the rest (chars; on keeps them), a paragraph centred by hand stood left again (ruler), also after a change to the ruler alone (centre) or to nothing (same), and a bold word in Header Style became plain (based). Text in other styles stays as it was (header). Text in a character style keeps that, but loses what was changed in it (inchar: italic). An edited character style takes back the text in it alone; the paragraph's ruler and other words changed by hand stay (char, charruler). Add to Style does the same as Edit… (add), and ⌘Z brings the changes by hand back, and the header's height (undo).
- Deleting a paragraph style gives its paragraphs their story's own style, ruler and characters: a centred 14-point paragraph became left-aligned Geneva 12 in Body Style (ES2 del14). Deleting a character style gives its text the paragraph style's characters: a word in Geneva 18 bold became Geneva 12 (delchar). What was changed by hand stays: a line made bold and right-aligned was so in Body Style (T21 gone), a margin that was not the style's was kept (delete), and a word in a new character style, made italic, was italic Geneva 12 (gonechar; each twice). A style that had the deleted one as its next has This Style again (ST13 nextgone, twice). One that was based on it is based on its base, and sets itself what it had from it: Two, based on One, a style of 18 points based on Body Style, got "Size = 18 pt." when One was deleted, and stayed 18 when Body Style became 14 (ST13 basegone, twice).

- Header and footer follow too, also those of a new document that nobody has typed in, and their bands become as high as their text needs, unless Page Setup sets the heights: with Body Style of 18 points 89 points high, with 24 points 113, and back at 65 after 24 points and then 10 (ST8 editnew, addsize, editgrown). With Body Style of 9 points and a line spacing of 8 they were 49 points high (ST9 bodyless). The main text moves along: a click where its first line had been was then above it (ST8 editnew).
- In a table's cells the text follows the same way (ST9, seven variants, each once in an opened document with a 3 by 3 table; the core replays them). Body Style made 18 points made the cells' text 18 points and their rows higher, as did Table Style with its Size box checked (body18, table18); with smaller text the rows kept their height (bodyless). Undo put the rows and the header's height back (undobody).
- A paragraph in a cell whose style is deleted gets Body Style, with its 1-inch margins, not Table Style: "B2" then took two lines in its narrow cell, and its row grew (ST9 delstyle). In a cell too narrow for them they are narrowed ([tables.md](tables.md), "Margins in a cell"). A row whose text needs less room afterwards stays as high as it was (T21 deletefit, twice).
- The footnote styles' boxes work the same way (ST8): Footnote Number Style made 18 points gave an 18-point number in the note (footsize), and with Super/Sub cleared the number stood on the line (footnumber).
- New…'s OK, Edit…'s OK and Delete are steps for Undo, in the Edit menu "Undo New Style", "Undo Edit Style" and "Undo Delete Style(s)" (ST8 newundo, newredo, pnewundo, editundo, delundo): ⌘Z takes the new style away, from the style sheet and the text, or gives the edited or deleted one back, and ⌘Z once more puts the step back. Choosing a paragraph or character style is "Undo Style Change" (by hand, once each).

## Clicks above the text and in a selection

Experiments C1 (four variants) and C1b (three runs, sixteen positions) clicked above the main text after leaving the ruler had scrolled the window to the top of the page, each case once; ST3 (six variants, once each) clicked inside a selection. All logged their actions: the core's session replays the 26 logs to the same text.

- A click in the header band at the top of the page, the header's height (65 points in a new document) from the page's top edge, does nothing: the selection stays as it was. On the screen that was every y from 62 to 124 with the page's top at y 60 (C1b), on the empty default header and on a header's text alike (C1 headertext: a click on "Head" left the insertion point where it was).
- A click between the header band and the first line puts the insertion point at the start of the text (a double click selects its first word, [mouse.md](mouse.md)), wherever it is across: y 126 to 146 (the first line's top at 149), at x 125 and x 300 (C1b, C1 gap). Whether a click above the text of a later page goes to the start of that page's text, as the core assumes, is not yet tested. A click on a footer or a note does nothing either, and a double click opens a header, footer or note ([screen.md](screen.md), V10).
- A click inside the selection puts the insertion point where it was clicked: in a word selected by a double click (0.6 and 1 second later), in a line selected by a triple click, in text selected with a shift-click, and in text selected by New…'s OK (ST3, all six: "X" then went into "bravo"). Whether a drag that starts in the selection moves the text is not yet tested.

## Undo

Experiment E2 (each variant run once) makes a small edit, photographs the Edit menu, presses ⌘Z, saves the text, then types "#" to show where the insertion point or selection was, and saves again. The core replays all these logs, and those of T17 and E11 below, and gets WriteNow's text.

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
| clickredo | "Alpha bravo", a click at its start, ⌘Z | `Alpha bravo` (redone) | `#Alpha bravo` |
| undomove | "Alpha bravo", a click at its start, "X", ⌘Z, a click at the end, ⌘Z | `Alpha bravo` | `Alpha bravo#` |

- Typed characters, Return, Delete and forward delete make one Typing step, until the insertion point is moved (by a key or a click) or another command runs; the next character typed then starts a new step. Moving the insertion point does not take the step away: ⌘Z after a click still undoes the typing before it.
- Undo puts back the text and the selection as they were before the step: the insertion point where the typing started, the cut or replaced text selected, the selection a Style command applied to.
- ⌘Z exchanges what there is now, text and selection, with what the step keeps. So Redo puts the selection back where it was when Undo was chosen, which is after the typing only if nothing moved it since (redo, clickredo; tabtwice below), and a second Undo where it was when Redo was chosen (undomove).
- Moving to another table cell, by Tab, ⇧Tab, an arrow key or a click, or between a cell and the main text keeps the step as well, and ⌘Z goes back to the cell or the text it was made in (T17, each variant once: "z" typed after "A1", Tab, ⌘Z took the z away and put the insertion point after "A1"; ⌘Z again put it back, with B1's text selected, as Tab had left it). Text typed in the next cell is a step of its own (tabtype).
- Tab in the last cell, which adds a row, is the step "Undo Duplicate Row", also right after typing: ⌘Z takes the row away, and once more brings it back with its first cell selected (T17 tabend, typeend, endtwice). The z typed in C3 before it stayed.
- So does a change of view: "One" typed in a note or "Head" in a header, Document View, ⌘Z shows the note or the header again, without the text, and after "Beta" typed in the main text and Footnote View ⌘Z goes back to Document View (E11 notedoc, headdoc, docnote, docheaddoc, each once).
- Insert New Footnote and Insert New Header are steps too, "Undo Insert": ⌘Z shows the main text, without the reference or marker and with its insertion point, also after a change to Document View in between (E11 noteins, headins, noteinsdoc).

### Which commands are steps (US1, US4)

Experiments US1 (87 variants) and US4 (34), each variant once after a fresh boot, typed a few words, did one thing, looked at the Edit menu before and after ⌘Z and typed "#". The core replays them to the same text, notes, rulers and paper, and names the steps alike; but for four with nothing to undo (nother, saveundo, copyrulers, setupruler, below) and copyfirst, whose text was not saved.

| The Edit menu says "Undo …" | After |
|---|---|
| Typing | typing, Return and Delete, also a Delete that finds nothing to delete, at the text's start or in an empty document (nnothing, ndelstart) |
| Copy, Cut, Paste, Clear | these; Copy only with something selected (ncopy, nclear, bcopy) |
| Font Change, Size Change, Style Change | the menus and their keys; each command is a step, also the same one twice: Larger, Bold and Italic, raising (nlarger2, nbold2, nraise2) |
| Ruler Change | the ruler and the alignment's keys ([ruler.md](ruler.md), "Undo") |
| Page Setup | OK in Page Setup, also with nothing changed (setupsame). Undo gives back the paper, the header's height and, after Ruler Reduction, the rulers (setupbands, setupredo) |
| Soft Hyphen | Insert Soft Hyphen |
| Insert | Insert Page #, Insert Date/Time…, a new header, footer or footnote |
| Page Break, Column Break | these |
| Insert Table | Insert Table… |
| Keep on Same Page, Allow to Cross Page | these |
| Import Styles | Import Styles… (US3 import): ⌘Z takes the styles away again, and once more brings them back (redo) |

- Copy is a step of its own: the typing before it can no longer be undone, and Undo gives back what was on the clipboard. With "bravo" and then "charlie" copied, Paste after ⌘Z puts in "bravo", and after ⌘Z twice "charlie" (copytwo, copyredo); after the first Copy of all, Paste is dimmed (copyfirst). Undo Cut does the same (copycut).
- Clear takes a space along where words are cleared, as Cut does (jclear, cleartext), and notes without asking (clearnote).
- Select All and moving about are no steps; the item stays (nselall).

### What ends a Typing step (US1)

US1 typed "Alpha", did something, typed " bravo" and pressed ⌘Z: did "Alpha" stay?

- It goes on, so that ⌘Z takes all of it: after Copy and Cut with nothing selected, Show Invisibles, Show Markers, Hide Graphics, Document View, Go to Selection, scrolling, twenty seconds of waiting, a forward delete at the text's end (bcopy, bcut, binvis, bmarkers, bgraphics, bdoc, bgoto, bscroll, bwait, bdelend), and a visit to the Finder and back (US4 finder).
- It ends, so that ⌘Z takes " bravo" alone: at any command that is a step, a Style, Size or Font command at the insertion point included (bbold, bboldtwice, bplain, bsize, bfont, bstyle, bpaste, bpastefss); with Copy Ruler and Copy Font-Size-Style (bcopyruler, bcopyfss); with a click where the insertion point is already, → at the text's end, and Select All (bsame, bright, bselall); with Save As, and with another window or a dialog, also one that is cancelled: Count…, Find, Page Setup, Insert Date/Time…, WriteNow Preferences…, Show Clipboard, a new document (bsave, bcount, bfind, bfindshut, bsetup, bdate, bprefs, bclip, bwindow).
- A soft hyphen, a page number and a break begin a step, and what is typed or deleted after them belongs to it: ⌘Z takes both, and it is then called Typing (bhyphen, bpagenum, bbreak, jcolumn, jbackhyphen). Two soft hyphens are two steps (jhyphen2). What is typed after a date, a new footnote, Cut, Clear, Copy, Paste, Bold, Keep on Same Page or an alignment key is a step of its own (jdate, jnote, jcut, jclear, jcopy, jpaste, jbold, jkeep, jcenter).

### Typing while the ruler is active (US5)

US5 (16 variants, each once) brought the ruler to the front with ⌘R or a click on it, pressed keys and then ⌘Z; the core replays them.

- ⌘R itself is no step and changes nothing (keyundo).
- The first character typed goes to the start of the paragraph, takes the ruler out of front and is a Typing step of its own. The next one starts another: after "xy" ⌘Z takes the "y" (key, key2, keymid, click, click2, clickmid).
- With text selected the character does not replace it: it goes to the start of the paragraph (keysel).
- Backspace, Return and ← act from there as well (keyback, clickback, keyret, keyleft); ⌘B does nothing (keybold).
- With nothing done since but typing, ⌘Z does nothing while the ruler is active. A tab stop set on it is a step, "Undo Ruler Change", as ever (tab).

So US1's bruler, where one character stayed after ⌘Z, is this rule.

### When there is nothing to undo

A new document's item is "Can't Undo". It is so again, and the last step can no longer be undone, after Save and Save As, Copy Ruler, Copy Font-Size-Style, and Page Setup that was cancelled (US4 savekey, savemenu, saveundo, copyruler, copyrulers, copyfss, setupmenu), and after typing in another document (US1 nother), as if there were one step for all documents. After Count…, Find, Show Clipboard and a cancelled Insert Date/Time… it stays (countmenu, findmenu, clipmenu, dialogmenu). WriteThen keeps the step in all these cases (docs/deviations.md).

## Headers, footers and footnotes

Experiments V2c, V2d, V3 and V4 (each variant once) made headers, footers and footnotes with the Format menu, edited them in the Header/Footer and Footnote views (spec/screen.md) and saved the documents. V4 logged its actions: the core's session replays all nine of its logs to the same stories, formats and header heights.

- Insert New Header (⇧⌘H) and Insert New Footer (⇧⌘F) put a marker at the insertion point in the main text and add a header (or footer) of four empty paragraphs in Header (or Footer) Style; the window switches to Header/Footer View with the insertion point in the new header's last paragraph, or the new footer's first.
- Insert New Footnote (⇧⌘N) puts a reference at the insertion point, raised and in 10 point (Geneva 10 Superscript in V3, after Geneva 12 text), and adds a note of one paragraph: its number, raised and in 9 point, then the insertion point, where typed text is 10 point and not raised. These are the looks of Footnote Reference, Footnote Number and Footnote Style as they are at that moment: with one of them at 18 point, or Body Style in Times or centred, the next note has that, also when there is another note already, which the change of the style has gone through too (NS1 notesize to secondnum, each twice). None of them names its style. The window switches to Footnote View.
- With text selected all three go in at the start of the selection, and the text stays: "one ¹two three" with "two" selected, also with a paragraph's end or another reference in the selection and in a table's cell (IS1 note, head, foot, noteback, notetwo, notemark, notecell). ⌘Z takes them out and leaves the insertion point there, with nothing selected (noteundo, headundo). Insert Page # and Insert Date/Time… put theirs in the place of the selected text (page, date).
- In those views the stories shown one below the other are one text to the arrow keys: ↑ on a note's line went to the line above it in the note before, at the same horizontal position, and ↑ from a footer's first line to its header's last. ↑ on the view's first line goes to the start of the first story, as in the main text (spec/keyboard.md), before a note's number. A click puts the insertion point in the story clicked.
- A header grows to hold its text: with six lines of Geneva 12 (96 points) the header height (0x120) became 97 points, one more than the lines, as the default 65 is for four, and the main text moved down on every page by as much. Set Header/Footer Height (Page Setup, 0x132) was off, as in a new document. It gets lower again as text goes, and the footer does the same: with "x" alone, or nothing, 17 points; after three Returns 113 and after four Backspaces 49 (HB1 headshort, headempty, headmore, headback, footshort, each once). Undo brings the old height back (undone). Page Setup leaves it alone: 17 points stay so after its OK, on landscape paper, and when Set Header/Footer Height was on and goes off again (setupsame, setupwide, setupoff, each twice).
- No header or footer gets higher than a quarter of the paper, in whole points: with sixty lines each has 198 points on US Letter, 153 on it in landscape, whether the paper is turned before or after, and 210 on A4; so has a header of thirteen lines, 209 points, on US Letter. All of the text is kept, but on screen and on paper it is cut off there, from the band's top (NS1 tallhead, tallboth, tallwide, widetall, a4tall, thirteen, each twice).
- With several headers the band is as high as the highest of them needs, wherever in the text their markers are (HB1, once each): 113 points with one of seven lines and one of a line, in either order and also when the second starts on a later page (headtwo, tallshort, shorttall); 33 when the tall one is cut down to two lines (headtwoback, bothshort). The four empty lines of the header that every document has from the start do not count beside others, nor beside a lower one that a marker brings in (headshort). Once the last marker is gone the band has the 65 points of a new document's empty header again (markgone).
- Document View brings back the main text with the insertion point after the marker or reference of the header, footer or note it was in (V4; [screen.md](screen.md), TH2). Text typed there takes the format of the text before the reference, not the reference's raised 10 point (four V4 variants).
- Deleting a marker or a footnote reference from the main text first asks, with a stop alert, "This operation will delete a header, footer, or footnote marker." (Cancel and OK, OK the default). OK deletes it with its header, footer or note; the following notes are numbered one lower. Cancel (⌘.) leaves everything as it was. Select All and Delete over a header marker deleted the header with the text (V4 hfdelete).

- Typing or Return over a selection with a marker or reference asks the same first; OK then deletes it and types the character (E5 typeover, retover). Cut does not ask, nor does Paste over such a selection (E5 cut, pasteover).
- Cut and copied text takes its notes and headers along: pasted, "Alpha¹ bravo" brought a second note with the same text, numbered in the order of the references (E5 cut, copysteps), and a header marker its header (pastehead). Undo after a cut or a deletion brings text, references and notes back, the text selected (cutundo, undodel).
- A table's cell may hold a footnote reference (E5 cellnote). Page Break in a cell does nothing (cellbreak).

E5 (12 variants, each once) and IS1 (11 variants, each once) logged their actions; the core's session replays them to the same main text, headers, footers and notes, in every format.

**A selection over several of them** (SA1, fifteen variants, each once: two notes, or two headers, in their view). In the Footnote view and the Header/Footer view what is shown is one text for the mouse and the keys:

- ⌘A selects all of the notes, or of the headers and footers. A drag goes from one into another, in both directions, and so does a Shift-click; the highlight runs to the paper's right edge and from its left edge on in the next one, the header's bar and the grey between them left out (bold, drag, dragup, sclick, headdrag).
- Bold, ⌘K and the centring key change all of it, also a part of the first and of the last, note numbers included (bold, size, center, drag, headbold).
- Typing, Backspace and ⌘X are refused: "You cannot delete or replace a selection that spans more than one header, footer, or footnote." Nothing changes, and the selection stays (type, back, cut; HB1 allheads).
- ⌘C copies it as paragraphs, with the notes' numbers, which stay numbers in the main text (copy).
- ← goes to the start of the first, before its number, and what is typed there goes before the number too; → and ↓ go to the end of the last (left, right, down).

SA2 (25 variants about this, each once) used the keys and the commands on two notes or two headers:

- → at the end of a note goes to the start of the next, before its number, and ← back from there to the end of the one before (right, headright, left); ⌥→ goes on to the end of its first word (word). ⌘→ stays in its line (end).
- ⌘↑ and ⌘↓ go to the first and the last line in the window, also in another note, in the same place across (top, bottom).
- With Shift all of these select on into the next note (shiftright, shiftdown, shiftup, shiftbottom). The step from a note's end to the next one's start counts as one character, which nothing shows. A bold selection that began at a note's end left that end bold for what is typed there.
- ⌦ at the end of a note or a header that has another below it is refused with the alert above (delend, headend); at the end of the last it does nothing (lastdel). Backspace at the start of one does nothing (backstart, headback).
- A soft hyphen and Text to Table over several are refused with the same alert (hyphen, table). ⌘V does nothing, without an alert (paste). Change Case and a paragraph style change all of them (case, style).
- ⌘Z takes a change of all of them back in one step and leaves them selected, also from Document View (undo, undotext).

With an empty line at the end of what is selected, bold is for that line too (headfoot; lastempty in the main text).

The core's session replays SA1's and SA2's logs to the same documents, but for word2, a double click on a note's first word ([deviations](../docs/deviations.md)).

## Formats at an insertion point

A Style or Size command at an insertion point changes nothing on the screen but is a step of its own, "Undo Style Change", also after a click elsewhere (E6 menu). The place keeps the format: after a click elsewhere and back, "z" was bold, in an empty line and between two words (E6 back, word). Undo takes it back (undo, undoaway). Select All and Bold also makes the empty lines bold (selected). A second command there works on the first one's format: Bold, a click away and back, Italic gave bold italic (wordtwice). A command on a selection around the place, or deleting the character before it, takes it away (wordspan, wordbs). An empty line's height does not follow until something is typed there. How the file keeps this is in [file-format.md](file-format.md). E6 (23 variants, each once) is replayed by the core.

## Paragraph styles

Experiments ST1 (seven variants, then an eighth), ST1b (once, step by step in pictures) and ST2 (five variants) applied and made paragraph styles from Custom ▸ Paragraph Styles and saved the documents. ST1 and ST2 logged their actions: the core's session replays them to the same text, formats, rulers and style sheet (but for ST1 pnewcenter, below).

- Choosing a style sets the ruler of every paragraph in the selection to the style's (Header Style centres, Table Style has 4-point margins and no tab stops) and gives their characters the style's character format, except text in a character style (see "Character styles"): a bold word and 14-point text became plain Geneva 12 with Body Style and with Header Style alike (ST2 bodybold, headerbold), and Footnote Style made the text Geneva 10. Then the paragraphs are selected with their marks, but for the last of the text, which has none: with "Alpha", "Bravo" and "Charlie", "#" typed after choosing Header Style in "Alpha" left "#Bravo" and "Charlie" (ST10, seven variants, once each: one paragraph and two, New…, Remove and in a table's cell; and the selections WriteNow saved).
- New… (⇧⌘Y) opens the Paragraph Style dialog (spec/dialogs.md) with the name Paragraph Style-1 selected; typing replaces it (ST2 order: Aardvark). Its definition shows the format of the paragraph with the insertion point (Size = 14 pt after Size ▸ 14). OK makes the style from the first selected paragraph's ruler and characters (ST2 twopara: from a 14-point paragraph and a 12-point one the style had 14 points), based on no style, and gives it to all selected paragraphs, whose text is then selected as above (ST1b: "Alpha" highlighted after OK).
- Return at the end of a paragraph in the new style gives the next paragraph the same style ("Next paragraph use: This Style", ST1 pnew; another style: see ST4 below).
- The new style is listed in the Paragraph Styles submenu and checked (spec/menus.md), and the window shows the style pop-ups (spec/screen.md).
- In ST1 pnewcenter, after New…'s OK, a click at y 70 left the selected text as it was, and Return then replaced it: leaving the ruler before had scrolled the window to the top of the page, so the click fell in the header band (see "Clicks above the text and in a selection").

## Remove, Add to Style, style keys and Import Styles (ST4)

Experiments ST4 (nine variants), ST4b (ten), ST4c (three) and ST5 (four), each variant once after a fresh boot, logged and saved; ST4a photographed the dialogs' pop-ups (spec/dialogs.md). The core replays all their logs but the imports to the same text, formats and style sheets, and makes the two imports from the saved source documents to the same results.

- Paragraph Styles ▸ Remove (its item shows a paragraph icon and a character icon) takes away what was changed by hand in the paragraphs the selection touches: their ruler goes back to the style's (ST4c removeruler: a right-aligned paragraph in Header Style was centred again), their characters to the paragraph style's, and characters in a character style to that style's, which they keep (ST4 premovelocal, ST4b removesize: an 18-point word in Header Style became 12 points; ST4b premovechar: an italic word in Character Style-1 lost its italic). Then the paragraphs are selected with their paragraph marks, but for the story's last (the saved selections). On paragraphs without changes it changes nothing (ST4 premove: the submenu still checked Header Style).
- Character Styles ▸ Remove (its item shows the character icon) does the same for the selected characters only: back to their character style's format (ST4b cremovelocal), or, in none, to their paragraph style's (ST4c cremoveplain: a bold word became plain). The selection stays.
- Custom ▸ Add to Style (⇧⌘Z) works the other way round: the style takes the selection's format, without asking, and the text in the style follows as after Edit… (spec "Editing and deleting styles"). With the selection in a character style, that style takes what it affects of the first selected character's format, if that differs from it (ST4 addchar: Character Style-1 took the italic given to one of its words, and its other word became italic); otherwise the paragraph style takes the first selected paragraph's ruler and characters, but for what a character style gave them (ST8 addsize: a 24-point word in a bold character style without Size made Body Style 24 points and not bold; addtrans: an italic word in a transparent bold style made Body Style italic; addboth: with such a word also made italic, only the character style changed), and leaves its unused numbers also when nothing differed (addsame) (ST4 addsize: a paragraph in Header Style made 18 points; the other paragraph in Header Style became 18 points too, and so did the default header's paragraphs, whose band grew from 65 to 89 points; ST4c addruler: right alignment; ST4b addbody: Body Style, and every paragraph with it). A style based on another then sets what differs from its base itself: Header Style's Affects gained Size.
- While the ruler is active the Custom menu is disabled, as R1 found for the other menus, and ⇧⌘Z did nothing (ST4b removeruler and addruler: nothing changed); a click in the text first leaves the ruler (ST4c).
- A style's ⌘ Key (spec/dialogs.md) applies it: ⌘5 gave the paragraph with the insertion point the style made with ⌘5 (ST4 cmdkey), ⇧⌘M likewise (ST4b keyshift). The Paragraph Styles submenu shows the key after the style's name ("Paragraph Style-1 ⌘5"). F5, F6 and F12 do the same (ST12 f5, f6, f12; once each), also with Shift (ST12 shift), and for a character style with the selected word (character); with Command they do nothing (command; ST4b keyf5 had been that by mistake). With Option, F5 opens the style's dialog to change it, as Edit… does (option), and so does choosing any style in its submenu with Option held (optionmenu); ⌥⌘5 does nothing (optiondigit). ⇧⌘V works like ⇧⌘M (shiftv). With a style's dialog open F5 does nothing (dialog).
- F1 to F4 are Undo, Cut, Copy and Paste (ST12 edit, once); a function key no style has does nothing (ST12 unused: F7).
- Next paragraph use: Return at the end of a paragraph in a style with Header Style as its next gave the new paragraph Header Style, centred, and "Bravo" typed there Geneva 12 rather than the 18 points before (ST4 nextuse). Return in the middle of such a paragraph splits it as usual: both parts keep the style (ST4b nextmid). Between two paragraphs the new one's mark has the next style's characters too (ST13 nextbetween, twice). What was changed by hand goes on in it: behind "Alpha" in a style of 18 points, made bold and right-aligned by hand, "Bravo" became bold and right-aligned in Header Style, of 12 points (ST13 nexthand, twice). In a table's cell it is the same (ST13 nextcell, twice).
- A new style based on another (ST5; spec/dialogs.md) follows its base in what its Affects boxes leave unchecked: a style based on Body Style with none checked became bold when Body Style was made bold with Add to Style (ST5 pfollow), as did WriteNow's own styles based on Body Style.
- Import Styles… opens a file dialog (spec/dialogs.md); the chosen document's styles come in without a question. A style whose name the document has replaces that style's definition, and the text in it follows (ST4b importclash: "Imported" of 14 points became the source's 18 points, and so did "Alpha" in it); WriteNow's own styles, the same in both documents, were rewritten likewise. Its base and next style become the source's too (ST13, twice each): in a document where One was based on Two, the source's One, based on none, and Two, based on One, turned that around (importring), and Two got One as its next style (importnext). The others are added (ST4 import: Imported and Character Style-1, listed in their submenus), the source's last one first: Zulu, Alfa and Mike, made in that order, got the numbers 8, 9 and 10 as Mike, Alfa and Zulu (US3 order). One with the name of a style of the other kind is added too, and the document then has both (US3 kindpara, kindchar). With a key that a style here has it is the other way round: One came with its ⌘5, and Uno, which had that, then had None (ST13 importkey, twice). US3's five variants with imports, each once, are replayed by the core to the same style sheet. See spec/file-format.md for the numbers.

## Around a table

Experiment T5 (each variant once, in an opened document of "above", a 3 by 3 table and "below"):

- Backspace before "below" and ⌦ after "above" do nothing: the table stays, and so do the two paragraphs (bsafter, delbefore).
- A selection from "above" into "below" takes the table along: "x" typed over it left "abxlow" in one paragraph, and Select All and Backspace left nothing (across, all).
- Cut and Paste, or Copy and Paste, of such a selection brings the table back, with its text on both sides (cutpaste, twice in a row; copypaste).

## Breaks and inserts

MK1 (each variant once, logged; the core's session replays the eleven logs to the same paragraphs, breaks and text) used the Format menu's inserts:

- Page Break (⇧⌘B) splits the paragraph at the insertion point, as Return does, and the new paragraph starts a new page; the insertion point goes to its start and the window scrolls to the new page. "Alpha" then a page break then "Bravo" gave two paragraphs, "Bravo" on page 2; with the insertion point before "bravo." in "Alpha bravo.", "Alpha " stayed on page 1 and "#" typed next went before "bravo.".
- Column Break does the same with a column break; in a one-column document the new paragraph also started a new page.
- Insert Page # puts the page number field at the insertion point; it shows the page's number ("Page 1 end").
- Insert Soft Hyphen (⌘-) puts a soft hyphen at the insertion point (spec/layout.md).
- Insert Date/Time… (spec/dialogs.md) puts the date ("Wed, Dec 23, 2026") or the time ("7:27 AM") at the insertion point: as plain text with Fixed Text, as a field with Updating Marker (spec/file-format.md), which shows the current date or time. On screen the field kept the time it showed when it was drawn: two minutes later the window still said 8:00 AM (P16 body, once), while the printout said 8:02 (spec/printing.md).
- Keep on Same Page (⇧⌘K) selected the paragraph, "Alpha bravo.", so "#" typed next replaced it; the paragraph stayed kept. With more paragraphs its mark is selected too, also after Allow to Cross Page and Paste Ruler (MK5, once each). MK2 (once each) kept the middle one of three paragraphs and, after Select All, all three: the kept paragraphs are what the selection touches (spec/file-format.md for the blocks). Allow to Cross Page (⇧⌘A) clears it (F3), but not for a paragraph with a picture higher than a line of text (P21, spec/printing.md). The core replays MK1's and MK2's logs to the same paragraphs and keeps. For the paragraph after a table alone it changes nothing: a table and that paragraph are kept together as they are (T20 keepafter, P20). Chosen with the lines beside it, the table is one run with those (keepall, P20 lowkept), and a line kept by itself above a table is a run of its own (keepnear; each once). WriteNow selects the table too there, so that typing next would ask or take it away; WriteThen selects the paragraph. On paper and on screen a kept run is not parted across pages (spec/printing.md, P15).
- A kept paragraph and Return (MK4, each variant once): at its end, the new paragraph is not kept; in its middle or at its start, both are. Joining two paragraphs keeps the first one's setting, and a kept paragraph pasted into one that is not leaves it so. The core replays the seven logs to the same keeps.
- Kept paragraphs next to each other are one run or several (MK7, 19 variants on the lines "one" to "four", each once and grow, copy, broken and returnrun twice; the core replays them to the same runs):
  - Keep on Same Page makes one run of what the selection touches: lines 2 and 3 kept one after the other are two runs (apart, up), kept together afterwards one (joined). A run that the selection touches in part stays whole and grows: lines 1 and 2 kept, then 2 and 3, are one run of three (grow), and line 2 of a run kept again leaves the run as it was (again). Allow to Cross Page for the middle one of three leaves two runs (allow), and it clears the Keep of a horizontal line (hline).
  - Return at the end of a paragraph in the middle of a run keeps the new one in it (returnrun); only behind a run's end is it not kept (MK4). Return at the start of the second of two runs gives it one paragraph more (return).
  - Two runs joined with Backspace or by typing over their border are one (join, delete), and a picture put in a run stays in it (picture).
  - A page break inside a run ends it: the rest of the run after the break is not kept any more (broken, brokenmid, brokentwo, brokenend), also when the break is deleted again (break).
  - Pasted, the first run of the copy goes on in the paragraph it is pasted in, with that one's setting; the runs after it bring their own (copy).
- Pictures and horizontal lines: [pictures.md](pictures.md).

## Inserting documents

File ▸ Insert Document/Graphic… with a document puts its text in the place of the selection (RTF does the same, see [import.md](import.md)). Experiment I1 did so 53 times, each variant once, with documents of WriteThen's and of WriteNow's making in short texts, and typed "#" after it. The core replays all of them to the same text, formats, rulers, styles, notes and headers.

- The document's first paragraph goes on in the paragraph it is put in, whose style and ruler stay (mid, one), but at the start of a paragraph it keeps its own (start), unless it is the document's only one (onestart). The paragraphs after it keep theirs. The rest of the split paragraph follows the document's last paragraph and gets that one's style and ruler (mid). The insertion point stands after the text put in, and "#" typed there has the format of its last character.
- Text that goes to another paragraph's style follows it as after Edit… (see "Editing and deleting styles"): what it had as its old style has it becomes as the new one has it, and what was changed by hand stays. So "Source" in a style of 18 points became Geneva 12 in a Geneva 12 paragraph (styled), and "Centred one", 18 points and bold by hand, became Times 18 bold in a paragraph in Times 24 (intimes).
- Styles go by their names. A style whose name the document already has is that one: its definition stays, and the text put in follows it (clash: 18 points became 14; clashchars; editbody, with a Body Style of 18 points in the source). Other styles in the source are added, also when none of the text put in uses them (styled).
- Footnotes and the headers and footers that markers bring in come along, and notes are numbered on in their order (notes, notesafter). Page Setup and the source's first header and footer do not (layout).
- Tables come along (grid), also into a footnote or a header (gridnote, gridhead). In a table's cell a table becomes lines of text, a tab between its cells, as with Table to Text (gridcell).
- In a table's cell and in a footnote or header the text goes in the same way; in a cell its paragraphs take the ruler of the cell's paragraph (cell, note, head). Page breaks and Keep on Same Page do not go along there (breakscell, breaksnote, breakshead).
- Notes and what header and footer markers bring in go along into a cell (notescell). A document that has any is refused in a footnote, header or footer, with the alert that pasting it there gives (notesnote, noteshead).
- Page breaks and Keep on Same Page come along (breaks). The paragraph it is put in and the ones before it in the same block ([file-format.md](file-format.md)) keep their own setting, and so do the paragraphs up to the source's first break or change of it (keptin, breakskept). After the last such place the rest of the split paragraph takes the source's, and with it the paragraphs that follow in its block, if the ruler and the characters where the two texts meet are the same (breaks, breaksstart, breaksthird); if not, only the rest of the paragraph does (breaksright, breakstimes, breaksbold, breaksallbold).
- The Edit menu then says "Undo Insert"; ⌘Z takes it all out (undo).

For a text file WriteNow first asks "Does the text file “…” have line breaks inserted?", with Cancel, Yes and No, the default. With No every line is a paragraph, also an empty one (words, quirks). With Yes only an empty line parts paragraphs: a line end between two lines with text becomes a space, or goes if there is a space before it already (wordsyes, quirksyes: "one", "two ", "three-" became "one two three-"); tabs and spaces at a line's start stay. A line end at the end of the file ends the last paragraph in either case. The text is in Body Style, put in as above (wordstimes, wordsright).

## Left out

- Inserting a document with other pages in its first header or footer, and which kinds of text file besides Mac ones WriteNow reads. The first header and footer do not come along (layout), and WriteThen reads the text files of today: UTF-8 and UTF-16, and those with a byte for each character, of Windows (1252) or in Mac OS Roman, whichever its letters look like; with any line ends.
- Plain text from another program, pasted: WriteThen gives it the format and the ruler of the insertion point, like typed text.
