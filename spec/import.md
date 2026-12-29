# Opening RTF

What WriteNow 4.0.2 does with documents of other programs, so far with RTF. RT1 looks at the lists of types and at the type of file WriteNow itself saves; RT2 opens 61 RTF files, most of them made by hand with one subject each, 14 saved by WriteNow, and saves each as a WriteNow document, which is what the statements below come from; RT3 is about the names, saving, closing, inserting and importing styles (16 variants, and one file that does not open). All three were run twice, with the same documents the second time. A word in parentheses is the variant of RT2, or of RT3 where that is said.

What WriteNow writes as RTF is in [export.md](export.md). MacWrite documents have a page of their own, [macwrite.md](macwrite.md).

## The types

- Open… and Insert Document/Graphic… (*Type of document to open:*, *Type of document to insert:*) and Import Styles… offer the same list (RT1): All Types, WriteNow, Text, Text with line breaks, EPSF, EPSF from TEXT, PICT, MacPaint, MacWrite II, MacWrite II Stationery, MacWrite, Microsoft Word, Microsoft Works (DB), Microsoft Works (WP), RTF, WordPerfect PC (5.0, 5.1), WordPerfect PC (Shows All).
- WriteNow saves RTF as a file of type `TEXT` with the creator `MSWD`.
- A `TEXT` file is taken for RTF by how it begins, whoever made it, with All Types chosen and without the question about line breaks (RT3 textedit). With the type RTF chosen, a file that is no RTF opens as text (RT3 nortf). A file of type `RTF ` is not in the list of files at all (RT3 rtftype).

## The document

- As with a document of WriteNow 2.2 ([file-format-2.md](file-format-2.md)), WriteNow makes a new document beside the file, called like it with " (WN4)" after the name: "letter.rtf" gives "letter.rtf (WN4)" (RT3 name). The RTF file is left as it was.
- The document counts as changed: closing it at once asks whether to save the changes to "source (WN4)" (RT3 close). ⌘S brings the Save As dialog with that name and the type WriteNow (RT3 save), so nothing is ever written over the RTF file. Revert to Saved goes back to the text as it was imported (B2, [export.md](export.md)).
- A file that was cut off, and one with nonsense after its first words, open as far as they go, without an alert (RT3 cut, garbage).
- Insert Document/Graphic… puts the text in the place of the selection with its formats, and the insertion point after it (RT3 insert, insertmargins). What has the file's own Body Style takes the document's; the file's other styles are added (insertstyles). Notes, headers and footers (as markers) and tables come along (insertnotes, insertbands, inserttable).
- Import Styles… takes the file's styles, its Body Style as well: text in Body Style changed from Geneva 12 to the file's Times 10 (RT3 import). A file without a style sheet gives Body Style margins of 1 1/4 inch and flexible spacing of 1 point (RT3 importbare).

## What WriteNow keeps, and what WriteThen does

Where the last column is empty, WriteThen does the same. Elsewhere WriteNow loses something its own documents can hold, or takes a file of today's programs for something else, and WriteThen keeps it.

### Characters

| In the RTF | WriteNow | WriteThen |
|---|---|---|
| Nothing said (bare) | Geneva 12 | |
| Fonts (fonts) | by name; one that is not in the table is the first | "Helvetica-Bold", as TextEdit writes, is Helvetica, and bold |
| Sizes (sizes) | whole points from 4 to 127; half a point is dropped | |
| `\b \i \outl \shad \strike` (look) | kept | also `\striked` |
| `\ul \uldb \uld` (look) | single, double, dotted; `\ulw` is single, under the spaces too | `\ulth` is thick, `\uldash` and its like dashed, and `\ulwave` single |
| `\expnd` (look) | Condense or Extend, whatever the number | also `\expndtw` |
| `\up \dn` (raise) | kept, in whole points | also `\super` and `\sub`, by a third of the size |
| `\cf` (colours) | the palette's own red for `\red255\green0\blue0`; of others the upper 8 of 16 bits, with zeroes under them | the colour as it is |
| `\cb \highlight` (colours) | left out | |
| `\caps` (look) | capitals | |
| `\scaps` (smallcaps) | capitals in a size about a fifth smaller, 12 to 10, 24 to 18, 10 and 9 to 8 | what was a capital keeps its size |
| `\v` (look) | shown, with a dotted underline | |
| `\embo \impr \lang` (look) | left out | |
| `\mac` and `\ansi` (text, ansi) | both read as Mac OS Roman, so that é of `\ansi` is another letter | as `\ansicpg` and the font's `\fcharset` say, also those for Chinese, Japanese and Korean, and UTF-8 |
| `\u8364?` (text) | the question mark | the character |
| Dashes, quotation marks, bullet, `\~ \- \_` (text) | kept; `\_` is an en dash | `\_` is a hyphen, but in WriteNow's own files |

### Paragraphs

| In the RTF | WriteNow | WriteThen |
|---|---|---|
| `\ql \qc \qr \qj` (align) | kept | |
| `\li \fi \ri` (indents, margins) | added to the page's margins, in whole points; a negative `\ri` is 0 | quarters of a point are kept, and so is a negative `\ri`, until it is saved: a WriteNow document has whole points, of which it gets the nearest, and none below 0 |
| `\tx` with `\tqc \tqr \tqdec` (tabs) | kept; `\tb` is left out | |
| `\tldot \tlhyph \tlul \tleq` (tabs) | a plain tab | each tab that goes to such a stop has the leader: a leader belongs to the tab, not to the stop |
| `\deftab` (deftab) | tab stops at every such distance after the last one, as far as the right margin | |
| No `\sl`, or 0 (spacing) | flexible, 1 point | |
| `\sl240`, `\sl-240` (spacing) | flexible, and fixed, 12 points | |
| `\sl480\slmult1` (spacing) | 24 points, as without `\slmult1` | twice the font's own height |
| `\sl1000` (spacing) | 50 points | flexible, 1 point: old programs write it for that |
| `\sb \sa` (spacing) | left out | kept, with `\contextualspace`: WriteThen has space between paragraphs, WriteNow has none ([file-format.md](file-format.md), "The space between paragraphs"). `\sbauto1` and `\saauto1`, for which Word has 14 points as a browser does, are 14 points, but none between the items of a list, above the first paragraph of the text or of a cell and below the last one of a cell |
| `\keep \keepn` (keep) | left out | Keep on Same Page |
| `\line` (breaks) | a new paragraph | so is it here, without the space that there is between paragraphs. The same goes for the line separator (`\u8232`), which TextEdit writes for it (compared once with `textutil` of macOS 27) |
| `\page \column`, `\pagebb` (breaks, keep) | a break, with an empty paragraph before it | without the empty paragraph |

### Styles

- The styles come along with their names. "Normal" and "Body Style" become Body Style, and the others are based on it (styles). `\sbasedon` and `\snext` say no more than that to WriteNow; WriteThen follows them.
- Character styles (`\cs`) are lost, and the text keeps its look (styles). WriteThen keeps them.
- The names that Word and LibreOffice give the styles of headers, footers, notes and their numbers are WriteThen's Header Style, Footer Style, Footnote Style and Footnote Mark.
- Lists come as text, with their bullets and numbers (lists).

### The page

- The paper, `\landscape`, `\margl` and `\margr` (as every paragraph's margins), the columns, the first page number and the first note's number are kept (page, margins, sections). `\margt` and `\margb` are not: the header and the footer are as high as their text needs (margins, bands). WriteThen gives them the heights that bring the text to those margins. Where a file says nothing they are an inch, as RTF has it, but not in WriteNow's own files, which never say it (X1).
- Sections are only breaks; the first one's columns count for all (sections).
- A header and a footer are kept with their page numbers, between blank lines (bands). `\headerl` and `\headerr` make one for the left and one for the right pages, and `\headerf` one for both, all three with their markers at the start of the text, in the file's order (facing). WriteThen keeps the first page's apart: its marker comes first, and the others' on the next page. Without `\facingp` it leaves out `\headerl` and `\footerl`: there are no left pages then.
- Footnotes are kept, and endnotes come as footnotes. Marks of the user's own become numbers (notes).
- `\chpgn`, `\chdate` and `\chtime` are kept as fields. The fields PAGE, DATE and TIME of today's programs are the text they showed last (fields); WriteThen makes them fields.

### Tables

- A table comes as a WriteNow table: columns from `\cellx`, contents with their fonts, single, double, thick, dotted and hairline borders, and shading in sixteen greys (table, cells, borders).
- WriteNow loses `\trleft`, so that the first column is too wide or too narrow by it (left), the margins in the cells (all get 4 points) and the cells' own indents, alignment and line spacing (cells), row heights (rows), merged cells (merged), most borders set for the whole row, dashed ones and their widths, and the cells' colours (borders). A black cell gets black text. WriteThen keeps them, as far as a WriteNow table can hold them: a dashed border is dotted, and text without a colour of its own in a dark cell is white. The table stands where `\trleft` says, though not left of the text's margin, where Word puts a table by the room in its cells, and not so far right that it leaves the text; rows in the middle or at the right (`\trqc`, `\trqr`) stand between the text's margins. What WriteNow does with `\trqc` and `\trqr` was not looked at.
- A row that lacks a cell gets an empty one, and what it has too many of goes into the last (rows).
- A table wider than the page stays as wide as it is, and one of 60 rows is one table of 1201 points, which no page can show (wide, long). WriteThen makes it as wide as the text, and parts it into tables of a page at most, each with room below it for the notes to what is in it.
- A table within a table comes out in pieces, its cells among the outer one's (nested). WriteThen puts its text in the outer cell, a paragraph for each cell.

### Pictures

- `\pict\macpict` is kept. `\wmetafile` and `\pngblip` become pictures too, but with data that WriteNow cannot draw (pict). WriteThen takes PNG and JPEG and leaves the others out.
- A picture that is there twice, as programs of today write it, `{\*\shppict{\pict\pngblip …}}{\nonshppict{\pict\macpict …}}`, becomes two pictures: WriteNow leaves out neither, though the first is marked as not to be shown when unknown. It is the same with the second first, and without the words round them. The one of PNG shows nothing (RT4, five variants, each twice). WriteThen reads the first and leaves out `\nonshppict`; from its own files it reads the second, which is the picture as it was.

## Files of today's programs

As Word, LibreOffice and TextEdit write them (word, libre, cocoa), WriteNow opens all three. In Word's it shows parts that are not text, such as the settings for formulas; accented letters and quotation marks written as codes come out as others. WriteThen leaves out every group that RTF marks as not to be shown when unknown, and the ones it knows to hold no text. What else it does was found with some 1,800 files of other people, beside what LibreOffice makes of them:

- The text of a box (`\shptxt`, and `\dptxbxtext` of Word 6) stands behind the paragraph that the box hangs on, as with a .docx.
- Tracked changes are read as if they were accepted: `\deleted` is left out.
- The box of a form (FORMCHECKBOX), which its field does not show, is ☐ or ☒, and a formula of Word 2007 (`\moMath`) is text in a line, both as with a .docx.
- WordPerfect marks the text of a character style as if it were not to be shown when unknown (`{\*\cs3 …}`). It is shown.
- WordPerfect's fonts of signs ("WP TypographicSymbols" and others) have its quotation marks, dashes, bullets and arrows at codes of their own. They become what they are.
- Text as light as the paper, which stood on a dark paragraph or box, is black, as with a .docx.

## What WriteThen does

`core/src/rtf_read.rs` reads RTF for both shells. The core does not know the shell's fonts and picture formats: the shell decodes the PNG and JPEG files first, and measures text where a table's cells need it.

- **Open…** makes a new document called "letter (WN4)", without the file's extension, which has yet to be saved. As with older documents no file is put beside the original.
- **Insert Document/Graphic…**, **Import Styles…** and the documents of a **merge** take RTF too; a merge leaves PNG and JPEG pictures out.
- **Paste** takes RTF of other programs where the system gives it, with formats, notes, tables and pictures but without headers, footers and the page. RTF does not say whether the last paragraph was copied whole, as some programs always end it: that is taken from the plain text beside it. What WriteNow does with another program's RTF on the clipboard was not looked at.
- **Files that were copied**, where the computer shows its files, are pasted as the pictures that are in them, and not as their names or places, which most systems put beside them as a text. Files without a picture are passed over. In a browser it is the first picture only.
- A character that Mac OS Roman lacks stays, also in a saved document, where WriteNow shows a `?` ([file-format.md](file-format.md), "The characters Mac OS Roman lacks"). A character of Symbol's own, such as α or ≠, becomes that sign in the font Symbol, so that WriteNow shows it too. Fractional Widths come with the word `\fracwidth`, which Word for the Mac has for the same. In RTF that WriteThen wrote every character stays as it was, in its own font, and a style keeps the whole of a long name. Codes in a font with `\fcharset2` (`\'61`, or `\u-3999` as Word writes it) are the character that has the code.
- Damaged and huge files are read as far as they go, within limits on groups, paragraphs, cells and pictures.
- Control characters are left out, but for those in RTF that WriteThen wrote: a document can have them ([macwrite.md](macwrite.md)), and they are written as `\uN\'xx`, or as the sign that Chicago shows for them.

What WriteThen writes itself it reads back the same, but for what RTF cannot say or WriteThen's documents and RTF say differently: a colour's lower 8 of 16 bits, the grey underlines, Condense and Extend together, a format chosen in an empty paragraph, a semicolon in a name, a style's ⌘ key and Affects boxes that change nothing, where on its page a header's marker stands (it comes back at the top), which cells were chosen, the Page Wrap Factor, Page Setup's percentages and Auto-Number Footnotes, and leaders other than `. · - _ =`. The full list is in `core/src/rtf_read/tests.rs`, which compares every document in the lab and made-up ones.

## Left out

- Whether WriteNow looks at RTF on the clipboard. WriteThen does: today's programs put it there, and text pasted from them keeps its looks.
- What the other types in the list become: only RTF was tried. They are of programs of the time.
- What WriteNow does with a file called "letter (WN4)" that is already there when it opens "letter" of RTF (for documents of WriteNow 2.2 it takes "letter (WN4)-1"): WriteThen puts no file beside the original.
