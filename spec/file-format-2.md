# WriteNow 2.2 and older: file format, opening and saving

WriteNow 4.0.2 opens documents of WriteNow 2.2 and older and can save as WriteNow 2.2 (*Save as type: WriteNow 2.2* in File ▸ Save As…). This page is about that format, and about what WriteNow does with such files. Where it comes from:

- **O1**: documents of earlier experiments, which differ in one thing, saved by WriteNow 4 as WriteNow 2.2 and opened again (63 variants, once each).
- **O2**: 24 documents that WriteNow 1, 2 and 3 themselves wrote between 1986 and the 1990s, opened by WriteNow 4 and saved as WriteNow 4 (once each): 18 of WriteNow 1 and 2, 6 of WriteNow 3. "The 27 old documents" below are those 18 and nine more of WriteNow 1 and 2 that were only read, not opened. They are public: shareware manuals, a magazine article and Apple's own label sheets, from disks and CD-ROMs of the time. None of them is in this repository.
- **O3**: documents that WriteThen wrote as WriteNow 2.2, opened by WriteNow 4 (49 variants, once each).
- **O4**: what opening an old document does to its name, its file and the question before closing (six variants, once each).
- **O5**: how long a paragraph may be in a 2.2 file (eleven lengths, once each).

No WriteNow 1 or 2 was run. What is said about those versions comes from their documents and from how WriteNow 4 reads them.

## The file

File type `nX^d`, creator `nX^n`, no resource fork and no signature. Numbers are big-endian; offsets count from the start of the data fork.

| Offset | Size | Meaning |
|---|---|---|
| 0x000 | 8 | 0 |
| 0x008 | 252 | the header |
| 0x104 | 252 | the header again |
| 0x200 | | the blocks, one after another to the end of the file |

WriteNow 4 writes the same header twice. In six of the 27 old documents the second is another one, with an earlier end of the file and other places for the indexes: the header of the save before. The first is the newer one in all six. WriteThen reads the first, and the second if the first leads nowhere.

A **block** is a length of two bytes and as many bytes of content, so at most 65 535. A **pointer** is a byte of flags and three bytes for the offset of a block, which leaves room for 16 MB.

### The header

Offsets from the start of the file, for the first copy. It is an earlier form of the tail of WriteNow 4's root ([file-format.md](file-format.md), "The root's tail").

| Offset | Size | Meaning | What WriteNow 4 writes |
|---|---|---|---|
| 0x08 | 4 | pointer to the index of the main text | |
| 0x0c | 4 | pointer to the index of the headers and footers | |
| 0x10 | 4 | pointer to the index of the footnotes | |
| 0x14 | 4 | pointer to a block of numbers of four bytes after its own length (2 bytes): *unknown*, perhaps words the spelling checker was to skip. 9 of the 27 old documents have 1 to 36 of them that look like chance numbers | 8 and one 0 |
| 0x18 | 4 | pointer to the Print Manager's print record (`TPrint`, 120 bytes) | |
| 0x40 | 2 | *unknown* | 0x0900, as in all old documents |
| 0x45 | 1 | 0xff for Show Markers: 1 of 27 old documents has it, and is the one that WriteNow 4 opens with the markers (O2). So it opened a file of its own in which it was put (MK9 at45; at 0x41 to 0x46 nothing did that for Hide Graphics) | 0, also when it is on (MK9 both22) |
| 0x49 | 1 | 0xff for Show Invisibles: 2 of 27 old documents have it, and are the ones that WriteNow 4 opens with the signs (O2). It opened a file of WriteThen's with it so too (MK9 ours22) | 0, also when it is on (MK9 four22) |
| 0x4e | 8 | the part of the document that the window showed: top, left, bottom and right in points, from the document's start. BatchPrint_Manual has 2576 at the top, 53 points into its fourth page of 841, and that is what WriteNow 4 shows on opening it (O2) | 86, 86, 349, 581 |
| 0x56 | 4 | to be added to that top and bottom, as in WriteNow 4 (0x112 of its root): 25 to 15312 in 21 of 27 old documents. With it WriteNow 4 opens them where they were, or at the end where they would reach past it: Crossword_Puzzler_Manual says 5216 and opened at 5093 (O2) | 0 |
| 0x5a | 2 | the height of the default footer and 1: 65 for four lines of 16 | 66 |
| 0x64 | 2 | the height of the header of the last page seen and 1, *likely* | 66 |
| 0x6a | 1 | 0xff for Auto-Number Footnotes, which WriteNow 4 turns on for those files and off for the others (O1, O2, O3: 112 files). In what it saves itself it is 0 for a document without footnotes, also when it is on | 0 or 0xff |
| 0x6b | 1 | 0xff for Fractional Character Widths (O1 fracwidths; O2, five documents) | 0 or 0xff |
| 0x6c | 2 | left binding margin | 0 |
| 0x70 | 2 | right binding margin | 0 |
| 0x75 | 1 | 0xff for binding margins that alternate (O1 alternate) | 0 or 0xff |
| 0x76 | 1 | number of columns | 1 |
| 0x77 | 1 | 1, 2 or 3 in the old documents, *unknown* | 1 |
| 0x78 | 2 | column width | 612 |
| 0x7a | 2 | where the last column starts: 0 with one, the column width with two, twice that with three | 0 |
| 0x7c | 4 | dots per inch down and across: 72 and 72, in two old documents 72 and 80. The latter's widths count in 80ths of an inch: the page is 680 wide, and WriteNow 4 leaves it at that | 72, 72 |
| 0x80 | 2 | Starting Page Number (O1 startpage5) | 1 |
| 0x82 | 2 | Page Wrap Factor: 6 in Apple's label sheets, else 24 | 24 |
| 0x84 | 2 | page height | 792 |
| 0x86 | 2 | page width, less both binding margins | 612 |
| 0x88 | 8 | how far the paper reaches around the printer's area, as in WriteNow 4 | 31, 30, 759, 582 |
| 0x90 | 2 | Ruler Reduction in percent (O3 ruler70): 100 in all old documents | 100, also when it is 70 (O1 ruler70) |
| 0x92 | 2 | the footnotes' Starting Number less 1, times 32 (O1 footstart3); the bits below: 1 in three old documents, *unknown* | 0 |
| 0x96 | 12 | the start of the selection: pointer to the text block, the offset in it, and where it is on the page | the first block, 8, 32767 |
| 0xa2 | 12 | the end of the selection | the same |
| 0xb8 | 2 | 0, 0x00ff or 0xff00, *unknown* | 0x00ff |
| 0xc0 | 16 | the length of the file, three times in old documents and then a number of its own | four times |

The lengths are in points. WriteNow 4 writes 66 for the header's and footer's height however high they are, and works the height out from the text when it opens such a file: a header with a picture of 128 points came back as high as it was (O1 G2 header).

The other words are 0 in what WriteNow 4 writes; in old documents some look like addresses in the Mac's memory (0x1c to 0x2f).

Reduce or Enlarge is in the print record, the word at offset 50, but only if the LaserWriter's driver filled it in: the byte at 24 is 3 then. The ImageWriter's driver has 576, 640 or 1728 there. The same goes for WriteNow 4's documents: some that came with WriteNow 3 and 4 have such a record.

### Index blocks

Entries of six bytes: a pointer to a text block and the height of its text in pixels. WriteNow 4 writes 64 for every height, 10 for a footnote; WriteNow 4 reads it all the same. The pointer's flags:

| Bit | Meaning |
|---|---|
| 0x80 | the entry stands for what a marker in the main text brings in; its text is in the index of the headers and footers or of the footnotes |
| 0x40 | the block holds paragraph records |
| 0x20 | the block holds character records |
| 0x10 | the block starts on a new page |
| 0x08 | *unknown*: set in many entries of old documents, with and without a page break; WriteNow 4 reads those with one as page breaks and does not write it |
| 0x04 | the entry is in use: set in all |
| 0x01 | the paragraphs have Keep on Same Page: WriteNow 4 reads it (O2, the label sheets and others), but does not write it |

An attached entry has 0x84 and what it brings in: 1 a footnote, 2 a header, 3 a footer. For a header or footer 0x20 says that it is for all pages, 0x40 for odd pages only, and neither for even pages only (O1 evenonly, oddonly): 0xa6, 0xc6 and 0x86 for a header. These are the flags of WriteNow 4's entries, with 0x40 and 0x04 the other way round.

The first two entries of the index of the headers and footers are the default header and footer; after them comes one for each marker in the main text, in the order of the markers, as in WriteNow 4. In the index of the main text what a marker brings in comes right after the text block with the marker. At the end of the index, after a block without one, WriteNow 4 finds the text but takes a header for odd or even pages to be for all (O3 oddonly, evenonly, once each).

A new document's default ones are four carriage returns without a record.

## Text

Mac OS Roman, paragraphs ended by 0x0d, tabs 0x09, with the same special bytes as WriteNow 4 has: 0xf0 the escape for the bytes from 0xf0 up (F3 highchars), 0xf3 a soft hyphen, 0xf4 a footnote's reference, 0xf5 and 0xf6 where a new header and footer start, and records from a byte of 0xf8 or more to 0xf7.

| Record | Fields |
|---|---|
| 0xff, characters | font (2 bytes, the Mac OS's font family number), size (1), style (1) |
| 0xf9, raised text | how far, in points (1 byte): 4 for Superscript, below 0 for Subscript |
| 0xfc, paragraph | left margin, right margin, first line (2 bytes each), alignment (1), line spacing (1), tabs (2 bytes each) |
| 0xfd, field | 0 the page number, 1 the date, 3 a footnote's number (all O1), 2 the time, which WriteNow 4 leaves out when it saves (O1 timemarker) but reads (O3 timemarker) |
| 0xfe, picture | height, width (2 bytes each), then the picture as in a PICT file without its first 512 bytes |
| 0xfa, tab with a leader | the character that fills the tab's room (1 byte): a full stop in the table of contents of one old document. WriteNow 4 reads it, but writes a plain tab in its place (LD1 as22, once) |

- The style's bits are WriteNow 4's: 1 bold, 2 italic, 4 underline, 8 outline, 0x10 shadow, 0x20 condense, 0x40 extend.
- The two character records are independent: text stays raised through a change of font.
- The right margin counts from the left edge: 540 on a page of 612 points is one inch from the right. In the main text and the footnotes that is the column's left edge. In headers and footers it is the first column's, and the width is that of all columns together, in whole points each: three of 182 on a page of 548 are 546 (O2, 33_Labels).
- The alignment is 0 left, 1 justified, 2 centred, 3 right, and 0x80 more for fixed line spacing. A tab is four times its place in points and its kind in the lowest two bits, as in WriteNow 4.
- Formatting holds from a record to the next, also from block to block, and also from one header, footer or footnote to the next. The heights in the indexes show the latter: in one old manual (O2, BatchPrint_Manual) a footnote of two lines without a ruler is 24 high after one whose line spacing is 12, and one of one line is 10 high after a spacing of 10.
- Text before the first record is Geneva 12 with a line spacing of 16 and margins of 1 1/4 inch: 90 points, or 100 on the page of 80 dots per inch, and 128 with a Ruler Reduction of 70 % (O3 ruler70). The main text has tabs at 1 1/2 and 5 1/2 inch, headers and footers are centred and have none (O2, Example_1 and Example_2). In a document with more columns the margins of headers and footers are a sixteenth of the column, rounded down: 14 for 234 points (O1 columns2), 17 for 274 and 11 for 182 (O2, label sheets), 19 for 306 (O3 columns2).

## Saving as WriteNow 2.2 (O1)

- *WriteNow 2.2* is in Save As…'s list between *Text with line breaks* and *RTF (Microsoft)*, and is a file of type `nX^d`. As with the text types only a copy is written: the window keeps its name, and ⌘S goes on with the document as it was.
- WriteNow says nothing about what is lost: no alert came for any of the documents, those with colours, strike-through and a table among them.
- Only a very long paragraph stops it. A paragraph of 49 900 characters was saved, one of 50 000 brought the alert "This operation cannot be completed because a picture or paragraph is too large." and left an empty file (O5; O1 onepara). A text of as many characters in short paragraphs is saved, cut into blocks of about 1570 bytes (O1 paras). WriteThen gives the same alert, but only from 65 535 bytes, the most that a block can hold; WriteNow 4 opened its file with the paragraph of 50 000 characters (O3 onepara).

What a document loses or gets on the way, each seen once, in O1's variant:

| In the document | In the 2.2 file |
|---|---|
| Geneva | font number 0, which is Chicago: WriteNow itself opens the file in Chicago (all variants) |
| a colour (red); Strike Thru (strike) | left out |
| double underline (underdouble) | plain underline |
| paragraph and character styles (pnew, ctype) | left out: the text keeps the look they gave it |
| Keep on Same Page (keep) | left out |
| Ruler Reduction (ruler70) | 100 %: the paragraphs' rulers stay as they are |
| a column break (columnbreak) | a page break |
| a soft hyphen in "bra-vo" (softhyphen) | the soft hyphen, and a space after it |
| the date with an updating marker (datemarker) | kept |
| the time with an updating marker (timemarker) | left out |
| a new header or footer in the middle of a paragraph | the marker comes at the start of the paragraph |
| a table (midtext) | the cells become paragraphs, with a date in the first and a page number before the paragraph after the table, which nobody put there |

Kept are the fonts' other numbers, sizes and styles, rulers, tabs, alignment, line spacing, headers and footers with their pages, footnotes, page breaks, pictures as large as they were made with the corner handle (corner), and of Page Setup the page's size, columns, binding margins and whether they alternate, starting page, Fractional Character Widths and the footnotes' first number. A picture with a part cut off gets the whole picture back (rightin). Fixed heights of headers and footers are lost (hfheight); Reduce or Enlarge stays in the print record.

## Opening

WriteNow 4 opens a document of WriteNow 2.2 or older by making a new one of it (O2, O4: each variant once):

- It writes a document of WriteNow 4 beside the old one, called like it with " (WN4)" after the name: "letter" gives "letter (WN4)", type `nX^2`. If there is one with that name already, the next is "letter (WN4)-1" (O4 twice). The old document is left as it was. On a disk where WriteNow cannot make files the document does not open.
- The window has the new name, and the document counts as changed: closing it at once brings the question whether to save the changes to "letter (WN4)" (O4 close). ⌘S brings the Save As dialog, with "letter (WN4)" as the name and WriteNow as the type (O4 save, typed).
- "letter (WN4)" stays on the disk whatever the answer is, also after Don't Save (O4 dont).
- The window shows the part that it showed when the old document was saved, not the start (O2, the label sheets and BatchPrint_Manual).
- Auto-Number Footnotes is as the byte at 0x6a says: on in all 16 documents of WriteNow 1 and 2, off in a document without footnotes that WriteNow 4 saved as 2.2.
- Nothing is said about any of this, and no alert came for any of the documents.

A document of WriteNow 3 (type `nX^2`) opens as itself: the window has its name and closing it asks nothing. Yet WriteNow wrote in the file: it was 24576 bytes long before and 23172 after closing (O4 three).

## What WriteThen does

`core/src/wn2.rs` reads and writes the format. Both shells open an old document as WriteNow does, as a new one with " (WN4)" after its name that has yet to be saved; they do not put a file beside the old one, as that happens when the user saves. Save As… has the type WriteNow 2.2 between Text with line breaks and RTF, saves a copy, and says the same as WriteNow about a paragraph or picture that is too large.

What it writes differs from what WriteNow writes where that loses something the format can hold, and WriteNow 4 reads all of it back (O3): Geneva's own number 3, the leaders of tabs, Keep on Same Page, Ruler Reduction, the time that updates, a soft hyphen without a space after it, a header's or footer's marker in the middle of a paragraph, a table's text without the stray fields, and Auto-Number Footnotes for a document without footnotes.

WriteThen reads what WriteNow 4 made of these files (O1 and O2, 86 documents, and 49 of O3) as it reads the old file itself: the same text, formatting, pictures, rulers and page. Of O3's documents that WriteThen wrote from a WriteNow 4 document or an old one, WriteNow 4 has the same main text and page as the original, and the same words in the headers, footers and footnotes, in all but four: a column break is a page break (columnbreak), headers have the height of their text (hfheight), a picture with a part cut off is whole (rightin), and a table is paragraphs (midtext). Cut short or with bytes changed, old documents are refused or read wrongly, but never bring WriteThen down (`wndamage`: some 7000 damaged files).

**Characters that Mac OS Roman lacks** are `?` here as well, with the record of [file-format.md](file-format.md), "The characters Mac OS Roman lacks". It is one more block, with the same content, after all the others at the end of the file; the length of the file in the header counts it. A block holds at most 65 535 bytes, so there can be several, each a record of its own; a block of text may be described in more than one, in order. Nothing changes a file of this format after it was written, as WriteNow 4 makes a new document of it; that one has the question marks, and the old file keeps the record. WriteNow 4 opened such a file like the others (UC1 olderlook, twice). What WriteNow 2.2 does with it is not known. As the copy is made for WriteNow, WriteThen tells the user once it is saved: "WriteNow shows question marks for 3 characters that it does not have. WriteThen still shows them in the copy."

**The space between paragraphs** (WriteThen's own too) has the record of [file-format.md](file-format.md), "The space between paragraphs", in one more block or several behind those. There are no tables here, so the numbers count paragraphs alone; and no styles, so theirs is lost, but the paragraphs keep what they have. The document WriteNow 4 makes of it is without space (UC2 olderlook, twice).

## Left out

A user can hardly notice these: WriteThen reads the old documents at hand as WriteNow 4 does ("Opening").

- The ruler of the first paragraph of the first header: WriteNow 4 gives it its own, centred, with single line spacing (16 points in Geneva 12) and margins of 1¼ inch, whatever the file says; all other paragraphs, headers and footers keep theirs (HB2 older: four documents, two boots each, and one that WriteThen wrote, once). With a return before it that has no records it keeps its ruler, and the return is what gets WriteNow's own (tried twice). Before a later header such a return takes the line height that holds where the text before it ends. WriteThen does not write one, as it would come back as a line that nobody typed.
- How far down WriteNow 4 opens such a document when the place is on a later page. One of 80 lines that WriteThen wrote with 1087 points as its place, on the second of three pages, opened at 281, the end of the first page (WP1 ours-older, once); BatchPrint_Manual opened at its 2576. WriteThen goes to the place itself.
- The words marked *unknown* above, the flag 0x08 of index entries before all.
- Whether it is the number of columns or their width that gives headers without a ruler a margin of a sixteenth of the column: the documents with one column all had one of 530 points or more, those with more columns had 306 or less.
- Whether WriteNow 4 takes an old document as the data document of a merge or for Insert Document/Graphic…; WriteThen does.
- What WriteNow 2.2 itself makes of these files, and what a column break was in it, if it had one: only documents that it wrote were at hand, not the program, and no document has shown one.
