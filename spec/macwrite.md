# MacWrite: file format, opening and saving

WriteNow 4.0.2 opens the documents of MacWrite, Apple's word processor of 1984, and can save as MacWrite. This page is about the versions before MacWrite II, which has a format of its own. Where it comes from:

- **Apple's Macintosh Technical Notes** 11, "Memory Based MacWrite File Format" (versions 2.0 and 2.2), 12, "Disk Based MacWrite Format" (version 4.5), and 13, on its clipboard. They describe the format so that others can read and write it, and Technical Note 0 allows copying them. What this page says of the bytes is from there, unless an experiment or the old documents are named.
- **247 documents** that MacWrite 4.5 to 5.0 wrote between 1985 and the early 1990s: manuals of shareware, a few of Apple's own notes. They are public, and none of them is in this repository. WriteThen opens all of them. libmwaw (its `mwaw2text`, as a black box) finds the same main text in every one but for one that it does not read, for control characters, and for fonts of signs, whose letters it changes into others. No document of version 2.2 or older was found.
- **MW2**: documents made by hand after the notes (`experiments/mw-files.py`), one subject each, opened by WriteNow and saved as WriteNow documents (46 variants, run twice, with the same documents the second time). Words in parentheses below are its variants. Fifteen of the 247 old documents were opened the same way (once): WriteThen has the same text, looks and rulers in the 13 that WriteNow opens; at the other two, whose print record is empty, it hangs (see norecord below).
- **MW3**: how WriteNow recognises a document, and what its name, saving, closing, inserting and importing styles do (14 variants, run twice, with the same results).
- **MW1**: 102 documents, most of them of earlier experiments and differing in one thing, opened by WriteNow and saved as MacWrite (run twice, with the same files the second time).
- **MW4**: 69 documents that WriteThen wrote as MacWrite, among them ones with a header, notes, tables, pictures and long texts and some of MW2's, opened by WriteNow and saved as WriteNow documents (run twice, with the same results; the files of the second run had a list of free places as well) and later four more, with a table in a header, in a footer and in a note and with question marks for what Mac OS Roman lacks, also twice).

MacWrite itself was not run.

## The file

File type `WORD`, creator `MACA`. Numbers are big-endian; offsets count from the start of the data fork. The resource fork has a string (`STR ` 700) with the letters of packed text, and one (`STR ` 801) with the numbers and names of the document's fonts.

The first word is the version: 6 for MacWrite 4.5 and later, 3 for 2.2 and older. The text is in three **windows**, the main text, the header and the footer. Each is a row of **paragraphs**, which are a ruler that holds for what comes after it, a text, or a picture. All measures are in dots of the printer that the document was made for: 80 to an inch across and 72 down on an ImageWriter, 72 both ways on a LaserWriter.

### Version 6

| Offset | Size | Meaning |
|---|---|---|
| 0 | 2 | 6 |
| 2, 4, 6 | 2 each | how many paragraphs the main text, the header and the footer have |
| 8 | 1 | not 0: the first page is a title page, without header and footer |
| 11, 12 | 1 each | not 0: the document has its footer, its header. The text of one that was taken out stays in the file |
| 13 | 1 | not 0: the rulers are hidden |
| 14 | 2 | the window that was in front: 0 the main text, 1 the header, 2 the footer |
| 16 | 2 | the first page's number |
| 18 | 8 | where the list of free places is, its length, and the room it has. It is in every one of the 247 documents, and its last entry of 8 bytes starts with the file's length |
| 40 | 120 | the Print Manager's print record (`TPrint`) |
| 160, 206, 252 | 46 each | the variables of the footer's, the header's and the main text's window |

Of a window's variables, offsets from their start:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 8 | where the selection starts and ends: the paragraph and the character |
| 12 | 4 | where the entries of its paragraphs are |
| 16 | 2 | how long they are, together: 4095 paragraphs at most |
| 18 | 6 | where the heights of its lines are, and how long that is. Each paragraph has a word with the number of bytes and those bytes, padded to a word: a line's height, and 0x80 more than the number of times if more lines have it |
| 24 | 12 | where the icons of the page number, the date and the time are: how far down and across each. One that was not put there is above the window's top (−14) |
| 41 | 1 | whether the heights of rulers count in the places of the icons. In the old documents where it is 0, the icons are 48 dots, a ruler's height, further down than they were to be seen |
| 42 | 4 | the size and style, and the font, that typing gets |

A paragraph's entry is 16 bytes:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 2 | height: 0 a ruler, positive a text, negative a picture or a page break |
| 2 | 2 | how far down it is, on its page |
| 8 | 1 | of a text: bits 0 and 1 its alignment, which counts when bit 6 (0x40) is set, or else its ruler's does; bit 3 (0x08) it is packed |
| 9 | 3 | where its content is |
| 12 | 2 | how long that is |
| 14 | 2 | the first line's format |

- A **text** is a word with the number of characters, the characters, a zero byte if they are odd in number, a word with the length of the formats, and those: six bytes each, with the place of the first character, the size, the style (1 bold, 2 italic, 4 underline, 8 outline, 16 shadow, 32 superscript, 64 subscript) and the font's number. The characters are Mac OS Roman, and the last one is a carriage return, but for the last paragraph's (and see nocr below).
- A **packed** text has half a byte for each of the fifteen letters used most, 0 to 14, and for others 15 and then the whole byte. The letters are ` etnroaisdlhcfp` unless the resource fork has others; 228 of the 247 documents have packed text, and all have these letters.
- A **ruler** is 34 bytes: the left and the right margin, a byte for the alignment (0 left, 1 centred, 2 right, 3 justified), a byte for the number of tabs, a word for the line spacing, the first line's place, and ten tabs. A decimal tab is negative. Places are counted from an inch from the paper's left edge. The spacing is in half lines more than one, so 0, 1 or 2; with 0x8000, six lines to an inch.
- A **picture** is its rectangle (top, left, bottom, right) and a QuickDraw picture. A **page break** is one whose picture has the letters `MAGICPIC` at offset 10 from its start.

### Version 3

The version, where the paragraphs start (2 bytes), and the numbers of paragraphs at 4, 6 and 8; the title page at 10, the footer's and the header's bytes at 13 and 14, the first page's number at 18, the print record at 20, three windows of 34 bytes at 140, 174 and 208 (the main text, the header, the footer; the icons at 12 in each), then entries of 8 bytes. The paragraphs follow one another, each with a word for its kind (0 ruler, 1 text, 2 picture) and one for its length. Their contents are as in version 6, but never packed, and a text's formats are followed by the heights of its lines. WriteNow opens such a file the same as one of version 6 (old, oldicons), and so does WriteThen.

## Opening

- WriteNow goes by the file's type: `WORD`, whoever made it (MW3 creator). One of type `PAIN`, which is said to be MacWrite's too, is not in its list (pain), and one of type `TEXT` is a text (text). There is no signature. WriteThen, which on a web page gets no type, takes a file for MacWrite if it starts with 6 or 3 and the numbers and places after that lead to paragraphs within the file.
- WriteNow makes a new document beside the file, called like it with " (WN4)" after the name, and closing it at once asks whether to save the changes (MW3 name, close). ⌘S brings the Save As dialog with that name and the type WriteNow (save). WriteThen does as with RTF ([import.md](import.md)): "letter" and "letter.mw" become "letter (WN4)", and nothing is written until the user saves.
- What is no MacWrite document though its type says so, and one that was cut off, WriteNow does not open: "Error during document conversion. The document couldn't be saved or opened." and "An unexpected error occurred while reading or writing the disk." (MW3 nonsense, cut). A paragraph that is said to be past the file's end shows the text of the one before it again (ends). WriteThen leaves such a paragraph out, and opens a damaged file as far as it goes; the places of the paragraphs are near the end of the file, and one that was cut off before them is no document for WriteThen either.
- **Insert Document/Graphic…** puts the text in the place of the selection with its formats and rulers, and the insertion point after it; headers and footers come along as markers (MW3 insert, insertbands, insertpicture, insertbreaks). MacWrite has no styles, so nothing takes the looks of the document's Body Style. WriteThen gives the same documents.
- **Import Styles…** brings styles of New York 12 without margins, whatever the file has: text in Body Style takes them (MW3 import). In WriteThen Body Style becomes what the file's text starts with.
- The documents of a **merge** can be MacWrite documents in WriteThen; WriteNow's merge was not tried with them.
- Zero bytes and line feeds in a text are left out (chars). The other control characters stay in the document: WriteNow draws a box for each in Geneva, but nothing for 5 to 8 (chars). In Chicago the codes 0x11 to 0x14 are ⌘, ✓, ◆ and the Apple logo (signs), with which manuals wrote ⌘Q. WriteThen keeps them all too, also in documents of WriteNow and in the RTF it writes, and shows those four in Chicago.

Where the last column is empty, WriteThen does the same.

| In the file | WriteNow | WriteThen |
|---|---|---|
| Fonts (fonts) | by number; one the Mac lacks is Geneva | by the names Apple gave the numbers, also those of fonts that are not there; an unknown number is Geneva |
| Sizes (sizes) | 1 to 127, those under 4 as 4; 0 and more than 127 are 12 | |
| Super- and subscript (raise) | 3 points up or down in every size; both at once is subscript | |
| Packed text whose letters are the file's own (packedown) | nonsense: it uses the usual letters | the same: a web page gets no resource fork, and no such document was found |
| Margins and tabs (margins, margins72, tabs, tabs72, halves) | in whole points, a right margin beyond the paper's edge as 0; the first line rounded from the left margin on | |
| Line spacing 1½ and 2 (spacing, spacingfonts) | flexible, 18 and 24 points in every size | one and a half and two times the height of the text's font, as in MacWrite |
| Six lines to an inch (spacing) | fixed, 12, 18 and 24 points | |
| Other spacings (spacing) | flexible, 1 point | |
| Alignment (align, justcode) | the paragraph's own, or its ruler's | |
| Carriage returns within a text (innercr) | paragraphs | |
| A text without a carriage return that is not the last one (nocr, nocralign, nocrruler) | goes on in the text after it, whatever that is, with the ruler and alignment of the first; a picture after it stands on its line | the same if words follow at once. If the next text is empty, or a ruler or picture comes first, it is a paragraph of its own, as in MacWrite: the 247 documents have sixteen such texts, all before an empty text or a page break |
| An empty last paragraph (empty, runs) | left out | kept |
| Page breaks (breaks, breakfirst, breakruler) | a break, with an empty paragraph before it | without that paragraph |
| Pictures (picture, picturemargin) | in a paragraph of their own, kept together, at the ruler's left margin | where they were in MacWrite |
| A picture without data (picturenone) | WriteNow hangs when it has to draw it | an empty paragraph |
| Paper (a4, landscape) | from the print record | |
| A print record of zeroes (norecord), as 6 of the 247 have | WriteNow hangs | US Letter |
| The first page's number (start0, start5) | kept | |
| Header and footer (bands, bandpicture) | from the first page on, with empty centred lines of 16 points above the header and below the footer: as many as fit best in what the printer does not reach | |
| A header or footer that was taken out (bandshidden) | left out | the same: MacWrite neither shows nor prints it |
| A title page (title) | has the header and footer all the same | they begin on the second page |
| Page number, date and time (icons, iconsalone, oldicons) | fields at the end of the last paragraph, in New York 12 | fields where the icons were in the line, with a tab stop there where the text does not reach, in the text's font |
| Styles (every variant) | Body Style is New York 12 without margins | Body Style is what the text starts with, so that ⌘-commands and new text fit in |

A document made for an ImageWriter had 80 dots to an inch, and a letter as many dots as it has points on the screen, so its lines held a tenth more than they do in WriteNow at the same margins. WriteNow keeps the margins where they were on paper, and so does WriteThen: lines end elsewhere than in MacWrite, and a long document has more pages.

## Saving

- *MacWrite* is in Save As…'s list after *Text with line breaks* ([dialogs.md](dialogs.md)). The file has the type `WORD`, the creator `MACA`, version 6, no resource fork and no packed text (MW1, every variant). WriteThen writes the same, and calls the file "letter.mw", as Macs and other systems of today know a document by its name; on the Mac it has the type and the creator as well.
- As with the text types only a copy is written: the window is still called Untitled-1, Save stays on, and ⌘S brings the Save As dialog with the type WriteNow (X2 macwrite, twice). So it is in WriteThen: the document still has its unsaved changes, and closing it asks.
- WriteNow says nothing about what is lost: no alert came for any of the documents of the table below. WriteThen has one message, once the copy is there, and only if words of the user or the space between paragraphs are missing in it: "3 characters that MacWrite does not have became question marks in the copy.", "MacWrite has one header for all pages, so the copy has only the first." (or footer, or both), "MacWrite has no space between paragraphs, so the copy has none.", or some of them together, and then "The document itself has not changed." What one sees as one character is one question mark and counts as one, such as 👍🏽, which is two for Unicode. Headers and footers count by page, as they are printed: a title page, or a marker that brings in the same header again, is no difference.
- WriteNow gives every line and paragraph the height 10 and puts all on page 1, for MacWrite to work out. WriteThen writes the heights that the lines have, and which page break they follow.
- WriteNow does not save every document. A paragraph of 19 254 characters was saved (P1/longpara), but one of 40 000 (F8/onepara, long) and a document of 4200 short paragraphs (many) brought "Unexpected error #-108 occurred while reading or writing the disk." and left an empty file.
- A MacWrite document has 4095 paragraphs at most, and each of them, and each picture, 65 535 bytes. What is more WriteThen does not save, and writes no file. Too many paragraphs are "This document is too long for MacWrite, which has room for 4,095 paragraphs, pictures and changes of the ruler.", for a ruler is one of them; a large one is "This operation cannot be completed because a picture or paragraph is too large.", as for WriteNow 2.2. A text of more than 30 000 characters it writes in parts without a carriage return between them, which are one paragraph again when WriteNow opens them (MW4 F8/onepara).
- WriteNow opens what WriteThen writes, with the same text, looks and rulers as WriteThen itself does, but for what it always loses (see Opening).

What a document loses or gets on the way, in MW1's variant. Where the last column is empty, WriteThen does the same.

| In the document | WriteNow | WriteThen |
|---|---|---|
| Geneva from the start of the document on (every variant) | New York | Geneva |
| Other fonts (times, courier, twofonts) | by number | by the number Apple gave the name; one without a number is Geneva |
| Strike Thru, Condense, Extend, colours (strike, condense, extend, red, blue) | left out | |
| An underline of any kind (underdouble to underdotted) | underline | |
| Super- and subscript (super, sub) | kept, not how far | |
| Styles (headerstyle, ST1/papply, CS1/capply) | left out: the text keeps the look they gave it | |
| A left margin that was moved, 36 points here (left150, inherit, returnafter) | the first line's indent counts twice: it stands 72 points in | where it was |
| Tabs that centre or end a text (tabcenter300, tabright300) | tabs on the left | one that ends a text is a decimal tab, where a text without a point ends too; one that centres it is on the left |
| Leaders (LD1/dot); more than ten tabs | plain tabs; not tried | plain tabs; the first ten |
| Flexible line spacing (spacing1, spacing2) | 15 and 16 points are one line, 17 one and a half, whatever the text's height | as many half lines of the text's own height as come nearest |
| Fixed line spacing (fixed, 16 points) | six lines to an inch | the same for 12, 18 and 24 points; others as flexible ones |
| Page break (pagebreak) | kept | |
| Column breaks, columns, Keep on Same Page (columnbreak, columns2, keep) | left out | |
| Soft hyphens (softhyphen, X1/hyphen) | spaces | left out |
| Typed quotation marks and dashes (X1/quotes) | left out: “never”—x is "neverx" | kept |
| The signs 0xf0, 0xfa, 0xfb, 0xfc and 0xff (highchars) | a space after each | kept as they are |
| Characters that Mac OS Roman lacks | it has none | question marks: the format has no place for what they were |
| Date, time and page number in the main text (X1/date, X1/page, pagenum) | left out | |
| A footnote (footnote, twonotes, X1/notes) | its number stays, the paragraph is parted there, and the notes come after it | the same, without parting the paragraph |
| A table (X1/table, T1/cells) | each paragraph of a cell is one of its own | a row is a line aligned left, with tabs where the columns begin, in headers, footers and footnotes too |
| A picture or a horizontal line (H1/inline, G1/resize, X1/line) | at the left margin, with an empty text before it if it starts a paragraph | where it stood |
| Header and footer (header, footer, X1/header) | with the empty lines that opening a file adds again; a document without them is said to have empty ones | without those lines; one that is not there is said not to be |
| Headers for left and right pages (V6/pair) | the one for left pages is the header, the other becomes text of the first page | the first one that has text. MacWrite has one header, and one footer |
| A header from the second page on (title) | on every page | a title page |
| Page number, date and time in a header (icons) | icons of the page number and the date in the same place in every document, wherever they were in the text: 51 points down, 30 and 236 across. That of the time is left out | icons where they stand, with spaces under them, for MacWrite prints an icon over the text. Opened again, they take the place of those spaces |
| Paper and reduction (a4, a4land, reduce75) | US Letter | the document's own print record |
| Binding margin (binding) | the text lies further to the right, its right margin comes in twice as far | the text lies where it was on the paper |
| The first page's number (startpage5) | kept | |

## Unknown

- What MacWrite 1.0 and 3.0 to 4.4 wrote. Technical Note 12 says that the versions between 2.2 and 4.5 may vary slightly.
- Documents whose resource fork has other letters for packed text (see above).
