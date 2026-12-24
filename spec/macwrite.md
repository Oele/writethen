# MacWrite: file format and opening

WriteNow 4.0.2 opens the documents of MacWrite, Apple's word processor of 1984, and can save as MacWrite. This page is about the versions before MacWrite II, which has a format of its own. Where it comes from:

- **Apple's Macintosh Technical Notes** 11, "Memory Based MacWrite File Format" (versions 2.0 and 2.2), 12, "Disk Based MacWrite Format" (version 4.5), and 13, on its clipboard. They describe the format so that others can read and write it, and Technical Note 0 allows copying them. What this page says of the bytes is from there, unless an experiment or the old documents are named.
- **247 documents** that MacWrite 4.5 to 5.0 wrote between 1985 and the early 1990s: manuals of shareware, a few of Apple's own notes. They are public, and none of them is in this repository. WriteThen opens all of them. libmwaw (its `mwaw2text`, as a black box) finds the same main text in every one but for one that it does not read, for control characters, and for fonts of signs, whose letters it changes into others. No document of version 2.2 or older was found.
- **MW2**: documents made by hand after the notes (`experiments/mw-files.py`), one subject each, opened by WriteNow and saved as WriteNow documents (43 variants, run twice, with the same documents the second time). Words in parentheses below are its variants. Fifteen of the 247 old documents were opened the same way (once): WriteThen has the same text, looks and rulers in the 13 that WriteNow opens; at the other two, whose print record is empty, it hangs (see norecord below).
- **MW3**: how WriteNow recognises a document, and what its name, saving, closing, inserting and importing styles do (14 variants, run twice, with the same results).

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
| 18 | 8 | where the list of free places is, and its length |
| 40 | 120 | the Print Manager's print record (`TPrint`) |
| 160, 206, 252 | 46 each | the variables of the footer's, the header's and the main text's window |

Of a window's variables, offsets from their start:

| Offset | Size | Meaning |
|---|---|---|
| 12 | 4 | where the entries of its paragraphs are |
| 16 | 2 | how long they are |
| 24 | 12 | where the icons of the page number, the date and the time are: how far down and across each. One that was not put there is above the window's top (−14) |
| 41 | 1 | whether the heights of rulers count in the places of the icons. In the old documents where it is 0, the icons are 48 dots, a ruler's height, further down than they were to be seen |

A paragraph's entry is 16 bytes:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 2 | height: 0 a ruler, positive a text, negative a picture or a page break |
| 2 | 2 | how far down it is, on its page |
| 8 | 1 | of a text: bits 0 and 1 its alignment, which counts when bit 6 (0x40) is set, or else its ruler's does; bit 3 (0x08) it is packed |
| 9 | 3 | where its content is |
| 12 | 2 | how long that is |
| 14 | 2 | the first line's format |

- A **text** is a word with the number of characters, the characters, a zero byte if they are odd in number, a word with the length of the formats, and those: six bytes each, with the place of the first character, the size, the style (1 bold, 2 italic, 4 underline, 8 outline, 16 shadow, 32 superscript, 64 subscript) and the font's number. The characters are Mac OS Roman, and the last one is a carriage return, but for the last paragraph's.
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

## Unknown

- What MacWrite 1.0 and 3.0 to 4.4 wrote. Technical Note 12 says that the versions between 2.2 and 4.5 may vary slightly.
- Documents whose resource fork has other letters for packed text (see above).
