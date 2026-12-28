# WriteNow 4 file format

What documents saved by WriteNow 4.0.2 contain, worked out by saving documents that differ in one property at a time and comparing them byte by byte, with WriteNow's own RTF export of the same document as a cross-check. Experiment F1 covers character formatting, F2 paragraph formatting, F3 document structure (breaks, headers, footers, footnotes, fields, special characters); each variant was saved once with a correct result (runs where the harness had gone wrong, for instance by losing typed text, were repeated). Nothing here comes from WriteNow's code or from other descriptions of the format. Certainty is stated per item; *unknown* marks bytes whose meaning is not yet clear.

All numbers are big-endian. Offsets are from the start of the data fork. WriteNow documents have file type `nX^2` and creator `nX^n`, and no resource fork.

## Container

A WriteNow document is a small store of blocks with a root that says which blocks are current. Saving writes changed parts as new blocks and a new root, and leaves the old blocks in the file.

### File header

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 8 | the ASCII signature `WriteNow` |
| 0x08 | 4 | `00 02 00 01`, presumably a format version: the documents of WriteNow 3 seen (type `nX^2`, 48 of them) have `00 02 00 00` and are otherwise read the same way |
| 0x0c | 4 | 0 |
| 0x10 | 16 | the **root pointer**: flags 0x40000000, the offset and the length of the current root block, 0 |
| 0x20 | 16 | 0 |

### Blocks

From offset 0x30 to the end of the data in use, the file is an unbroken chain of blocks. Each starts with a 16-byte header:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 4 | length of the block, header included |
| 4 | 4 | 0 for the blocks a new document starts with; for blocks written later, the block's own offset, in most documents plus 0x10000, in one plus 0x8000; meaning *unknown* |
| 8 | 4 | *unknown*; differs from save to save (a checksum or a serial number?) |
| 12 | 2 | block type |
| 14 | 2 | 0 |

**After the last block.** While a document is open the data fork is longer than the chain: small documents have 4096 bytes then, and larger ones a multiple of 2048 too, with zeros or what was in the Mac's memory after the last block. Closing the document cuts the file off at the end of the chain, also when nothing was changed (UC1 look, afterlook). So WriteNow does not read or keep what a program puts after the last block: a record there was gone after the document had been opened and closed (UC1 afterlook, twice), and its first save writes over it.

WriteThen's files end at the last block too, and WriteNow leaves such a file alone when it is opened and closed: the same bytes and the same date, for a short document (twice) and one of 200 lines (once), as for one that WriteNow had saved and closed itself (twice; ZE1 cut, longcut, own). Before, WriteThen filled its files with zeros up to a multiple of 4096 bytes, and WriteNow cut those off (ZE1 padded, twice). A document of WriteNow's own that had been copied off the disk while it was open kept its 4096 bytes (taken, twice). The date stayed in all of these; T19 and MG5, which saw a new one on WriteThen's files, had put them on the Mac's disk without a date.

**Blocks that nothing points at.** WriteNow leaves them alone: the old ones of its own, and one of a type that it does not have. UC1 (each variant twice, with a block of type 0x5754 before the root of a file that WriteThen wrote) found that block again, byte for byte and in its place, in the file after opening and closing, after one save and after three, with the document closed and opened in between, in what Save As made, after Revert to Backup, after all of the text had got another font, and after closing with *Compact* checked. In each of these WriteNow only added blocks behind the ones that were there.

The blocks a new document starts with sit in the same place in every document: the first root at 0x30, then the default header, footer and main text, their index blocks, and the settings, colour, style and font blocks, up to 0x78b. Blocks written by a save follow; the last block written is the new root.

### The root (block type 0)

The root's content begins with an entry (flags, offset, length) that points at the previous root, the document as it was saved the time before: 0x30, the empty document, after the first save. The length there is 0. A later save sets the entry in the root before it to 0, so that a file holds one backup, and Revert to Backup only makes the file header point at that previous root, with the length 0 there too (B1). After the entry come 8 zero bytes, and then, at offset 0x14, ten **slots** of 12 bytes: flags, offset, length. Flags with bit 0x80000000 set mark an unused slot. What the slots point at:

| Slot | Block type | Content |
|---|---|---|
| 0 | 1 | index of the main text |
| 1 | 1 | index of the headers and footers |
| 2 | 1 | index of the footnotes |
| 3 | — | unused in every document so far |
| 4 | 3 | the document settings (below) |
| 5 | 4 | colour table |
| 6 | 5 | style sheet |
| 7 | 6 | font table |
| 8 | 7 | *unknown*; eight zero bytes in every document so far |
| 9 | — | unused in every document so far |

The roots of all 41 F1 and F2 documents (25 and 16) follow this layout. What slots 1 and 2 hold comes from one exploratory document with a header and a footnote; experiment F3 is to confirm it.

After the slots come 334 bytes of document state, described below ("The root's tail").

### Index blocks (block type 1)

Entries of 16 bytes: flags, the offset and length of a block, and a number that matches the height in pixels of the text it points at (16 for one line of 12-point Geneva with 16-point spacing, 32 for two such lines, 18 for a line with a superscript, 64 for a header of four empty lines).

The flags:

| Bit | Meaning |
|---|---|
| 0x80000000 | entry unused; such entries keep stale offsets |
| 0x40000000 | entry in use |
| 0x20000000 | the block holds character format records |
| 0x10000000 | the block starts on a new page (Format ▸ Page Break before it) |
| 0x08000000 | with 0x10000000: the break is a column break (Format ▸ Column Break) |
| 0x04000000 | the block holds paragraph format records |
| 0x01000000 | Keep on Same Page; Allow to Cross Page clears it |
| 0x00200000 | the block has a table; in the main text WriteNow sets Keep on such a block too |

The two "holds records" bits match the block's content in all 68 entries WriteNow wrote in the F1 to F3 documents. The new-document template's entries for its default header and footer have neither bit, although those blocks hold both kinds of record.

**Attached stories.** After the entry of each of its text blocks, the main text's index has one more entry for each footnote reference and each new-header or new-footer marker in that block, in the order of the markers. (A file that had them after a later text block than the one with the markers brought *Out of memory!! Your last change will be undone and all open documents will be saved before exiting.*, and WriteNow quit: UC1, in each of four runs. With them in their places it opened.) Such an entry points at the same block as the footnote's, header's or footer's own index entry (offset and length), has height 0, and has the flags 0xc0000001 for a footnote, 0xe0000002 for a header and 0xe0000003 for a footer: the unused bit is set, so a reader that skips unused entries skips these. For a header or footer the flags also say which pages it is for, as the Even and Odd check boxes on its bar in Header/Footer View set it (V6, each once): 0xe000000n with both checked, 0xc400000n with Even unchecked (odd pages only), 0xc000000n with Odd unchecked (even pages only). Nothing else in the file changed with the boxes. Seen in all four F3 documents with such markers (footnote, twonotes, header, footer). WriteNow needs them: in F6 it stopped the Mac when it opened a document with a footnote or a header marker but without these entries (one run each). Where a damaged file has more markers than stories, WriteThen gives the last ones empty ones; WriteNow's way is not measured.

**The main text** (root slot 0) is split into blocks at page and column breaks: a page break between two paragraphs ends one block, and the next block's entry has the break bit. Without breaks, a typed text is one block, however long: one paragraph of 51 200 characters was one (F8 onepara). Pasted paragraphs come as blocks of their own: a paragraph of 800 characters doubled six times with Select All, Copy and Paste was saved as 65 blocks, 31 of them with the flag 0x00400000, whose meaning is *unknown* (F8 paras). WriteNow opens both kinds (againonepara, againparas). No block may be taller than 32 767 pixels: 2047 lines of 16 pixels in one block opened (F9 lines2047), 2048, 2060 and 2500 did not, nor did one paragraph of 2100 lines; WriteNow said "That operation can't be completed because a resulting paragraph would be too tall". After pasting 20 lines into a block of 2040 lines, WriteNow saved it as 20 blocks: each ended with the first paragraph that brought it to 500 characters, and the last held the rest, 850 characters (F9 typed, once). WriteThen starts a new block before one gets taller than 16 384 pixels; WriteNow opened such files of 2500 and 9000 lines with all their text (F9 cut2500, cut9000). Keep on Same Page is a property of a block, not of a paragraph: keeping the middle one of three paragraphs split the main text into three blocks, "One", "Two" (with the keep bit) and "Three", and keeping all three gave one block with the bit (MK2, once each). Kept blocks next to each other stay apart (MK7 apart, up; T20 keepnear, a kept paragraph right above a table): each is a run of its own, which is not parted across pages, while a page may end between them. The core keeps a flag per paragraph, and a second one where a run begins right after another, and writes each run as a block of its own. Its main text index flags match WriteNow's in all documents with keeps (F3, MK1, MK2, MK4 to MK7, P21). Until MK7 it wrote kept runs next to each other as one block, and read them so.

**Blocks with a table** (P20, and the more than 560 documents with tables that WriteNow saved in all the experiments). In the main text a table and the one paragraph after it are a block, with 0x01200000; the paragraphs above and below are in others. Kept paragraphs beside them that were chosen together with them are in the same block, and so is a table put in the line below another. A header, footer or note is one block, tables or not, with 0x00200000 if it has one. WriteThen writes the same blocks with the same flags for all of them but these:

- A table with a paragraph after it that is taller than a page's window gets no Keep, unless Keep on Same Page was chosen for them: with it WriteNow ends in a system error when it prints them ([printing.md](printing.md), "Tables on pages").
- Tables below each other are in a block each, unless a file of WriteNow's has them in one.

Until P20 WriteThen put all the text after a table, up to a break, a kept paragraph or the next table, in the table's block. WriteNow showed and printed all of it on one page, 90 lines from 303 points above the printable area to 390 below it (P20 written, twice), and left the blocks as they were when it saved the document. Reading such a file, WriteThen takes the paragraphs after the first one as not kept, and saving it mends it. A run of WriteNow's looks the same if it starts with a table, has more paragraphs after it and ends at a break, before another kept block or with the text: its Keep on Same Page is lost beyond the first paragraph.

**Headers and footers** (root slot 1): a new document's index lists a default header and a default footer, each four empty paragraphs in Header or Footer Style. Format ▸ Insert New Header (or Footer) puts a marker byte in the main text (below) and adds a block at the end of this index. The new header starts with the default header's four empty paragraphs, the insertion point in the last one; the new footer has the insertion point in the first.

**Footnotes** (root slot 2): one block per footnote, in the order of their references in the main text. A footnote's text starts with the footnote number field in Footnote Number Style, then the note in Footnote Style.

Block type 3 (root slot 4) holds a table of settings blocks: a count (8, or more with pictures: see "Picture records"), 4 zero bytes, and as many entries of 12 bytes (flags, offset, length). In every document the first entry points at a block of type 15, the second at one of type 13, and the other six are unused (flags 0xc0000000, offset and length 0).

The block of type 15 holds 8 bytes and then the Print Manager's print record (`TPrint`, 120 bytes, as Inside Macintosh describes it), as the LaserWriter 8 driver fills it in. Its first 8 bytes are 0 in a new document; after a save the 16-bit word at offset 2 differs from save to save, even between saves of unchanged documents (F5's three controls). Landscape orientation swaps the page and paper rectangles and changes `wDev` from 0x0347 to 0x0345; Reduce or Enlarge 75 % stores 75 where 100 was, at offset 0x3a of the block (in `prXInfo`). `iPageV` and `iPageH`, at 0x22 and 0x24 of the block, are the sheet's height and width in 120ths of an inch: 1320 and 1020 for US Letter, also turned or at 75 or 80 %, 1680 and 1020 for Legal, 1403 and 992 for A4, 1180 and 832 for B5. If they are another sheet's than the page's, Print Preview and Print only say "The page size was previously set up for a different printer.  Please choose Page Setup before previewing." (or "printing.", HB2). That holds for the LaserWriter's driver only, which has 3 in the byte at 0x20 of the block: documents made with an ImageWriter have 576, 640, 1440 or 1728 at 0x3a (WriteNow 3's samples and [older documents](file-format-2.md)). The block of type 13 holds 20 bytes, 12 at offsets 10 and 14 and zeros elsewhere, in every document; their meaning is *unknown*.

### The root's tail

The root's 334 bytes after the slots hold Page Setup settings, the selection and the end of the chain. Experiment F5 changed one setting in File ▸ Page Setup per document and saved it (each variant once, with three unchanged documents as controls); the other fields come from comparing the 187 documents saved in experiments so far with each other and with a new document's root, the first block of every file. Offsets count from the start of the root's content, so the tail starts at 0x8c.

| Offset | Size | Meaning | New document |
|---|---|---|---|
| 0x8c–0xa7, 0xb4 | | 32-bit words that look like addresses in the Mac's memory (0x03dd…); they differ between runs of WriteNow | 0 |
| 0xb0 | 2 | the top of the window on the screen: 60 for the first one, 70 for the second, and 130 for one that was moved 70 down (WP1 window) | 0 |
| 0xb2 | 2 | its left: 1, and 41 for that one, which was moved 40 to the right too | 0 |
| 0xbc | 4 | 0xff807ef0, the value of Body Style's character masks | 0xff807ef0 |
| 0xc0 | 2 | 0xf380, the value of Body Style's paragraph masks | 0xf380 |
| 0xd6–0xdd | | *unknown*; 2, then 0x0aa8 or 0x0b06, 0xffff, 0xffff in saved documents | 0 |
| 0xec | 2 | 0x0900, *unknown* | 0x0900 |
| 0xf0 | 2 | 0x00ff in all saved documents but one, *unknown* | 0 |
| 0xfa | 2 | 0xff00 marks a document that **nobody has saved**: WriteNow deletes its file when it is closed ("What a writer must write", MG5). 0 in saved documents, 0x00ff in some (151 of some 1600, *unknown*) | 0xff00 |
| 0x1c2 | 2 | 0xff00 in a new document, 0 in saved ones; alone it does no harm (MG5 fa) | 0xff00 |
| 0xfc | 2 | 0x00ff in 116 of 187 saved documents, else 0; it differed between F5's unchanged controls | 0 |
| 0xf6 | 1 | 0xff with Hide Graphics on (MK9 graphics; G2 hide and L10 graphicsoff, and in no other of 3643 documents) | 0 |
| 0xf9 | 1 | 0xff with Show Markers on (MK9 markers; MK1, MK2, MK3, G5: 36 documents, one of them made by a user of an older version) | 0 |
| 0xfe | 1 | 0xff with Show Invisibles on (MK9 four; so in all 26 of 3643 documents that were saved with it, three of them made by users of older versions) | 0 |
| 0xf2 | 1 | what the window shows: 0 the pages, 1 Footnote View, 0xff Header/Footer View (15 documents, WP1) | 0 |
| 0x10a | 8 | the part of the pages that the window shows: top, left, bottom and right in points. The top is 85 in most saved documents, where the main text starts at 89 | 0 |
| 0x112 | 4 | to be added to that top and bottom, 0 in most documents. Up to 30757 has been seen, in documents where the window had gone far down; with 32768 and 65536 there WriteNow opened a document of 200 pages at 40000 and 80000 points (WP1 deep, deeper) | 0 |
| 0x122 | 4 | how far the main text is scrolled while the window shows another view; else what it was the last time | 0 |
| 0x11e | 2 | footer height in points (Set Header/Footer Height); WriteNow paginates by it and by 0x120 also when the flag at 0x132 is not set (P4) | 65 |
| 0x120 | 2 | header height in points | 65 |
| 0x12c | 4 | 72 and 72, presumably the resolution | 72, 72 |
| 0x130 | 2 | Starting Page Number: 5 here numbered the pages from 5 (P14) | 1 |
| 0x132 | 2 | flags: 0x8000 Auto-Number Footnotes, 0x4000 Fractional Widths, 0x1000 Alternate (binding margins), 0x0400 Set Header/Footer Height | 0x8000 |
| 0x134 | 2 | Page Wrap Factor in points: with 6, 48 or 64 put here, Page Setup showed that factor and WriteNow paginated as with it set in the dialog (P11, once each) | 24 |
| 0x136 | 2 | page height in points, divided by the Reduce or Enlarge factor: 792 for US Letter, 1056 at 75 %, 612 in landscape | 792 |
| 0x138 | 2 | page width in points less both binding margins, divided by the factor: 612, 816 at 75 %, 558 with binding margins of 36 and 18 points, 792 in landscape | 612 |
| 0x13a | 8 | the paper rectangle around the page, divided by the factor: how far the paper reaches above and left of the page (31 and 30 points for US Letter on the LaserWriter), and where it ends below and right (761, 582); the print record's `rPaper` with the first two negated | 31, 30, 761, 582 |
| 0x142 | 2 | Ruler Reduction in percent: what was set, 25 to 400 (D3, 20 documents) | 100 |
| 0x144 | 2 | the footnotes' Starting Number less 1: 4 here numbered the notes from 5 (P14) | 0 |
| 0x146 | 2 | left binding margin in points | 0 |
| 0x14a | 2 | right binding margin in points | 0 |
| 0x14e, 0x152 | 2 each | footer and header height again where they are set in Page Setup (0x0400 at 0x132): the same as 0x11e and 0x120, and what WriteNow goes by (HB2, below); else mostly 0 | 0 |
| 0x168 | 1 | Number of Columns; WriteNow printed a file written with 2 or 3 here in that many columns (P13) | 1 |
| 0x169 | 1 | 1 in saved documents, *unknown* | 0 |
| 0x16a | 2 | column width in points: the width at 0x138 divided by the number of columns, rounded down (T22 body4: 148 of 595) | 612 |
| 0x16c | 2 | 306 with two columns, 0 with one: perhaps where the second column starts; WriteThen writes the column width for any number of columns, and WriteNow took 204 with three (P13) | 0 |
| 0x18a | 2 | 0x4000, *unknown* | 0x4000 |
| 0x18e | 16 | the start of the selection (below) | |
| 0x1a2 | 16 | the end of the selection | |
| 0x1b4 | 2 | *unknown*; 101 in most saved documents, other values in some | 0 |
| 0x1b6 | 2 | 0x0300, *unknown* | 0x0300 |
| 0x1ca | 4 | the end of the chain: where the next block will be written | |
| 0x1ce, 0x1d2 | 4 each | the same value twice more | |
| 0x1d6 | 4 | the room for the chain: the first multiple of 0x8000 above its end in 1034 of 1037 documents, one or two pieces of 0x8000 more in the others (F8). With 0x8000 there in a file whose chain ended past 0x8000 WriteNow said "Unexpected error #-21 occurred while reading or writing the disk" and opened nothing (F8, six files) | 0x8000 |

Fields not in the table are 0 in every document seen.

Each end of the selection is 16 bytes: the offset of the text block it is in (4 bytes), its offset in that block counted from the start of the block header (4 bytes: 16 for the first character), the top and the left of the insertion point on the page in points (2 bytes each), 2 zero bytes, and the height of its line in pixels (2 bytes). In the 41 F1 and F2 documents, saved with the insertion point after the typed text, the offset is that of the final carriage return; the left edge is the insertion point's x on the page, 72 at the left margin. The top was 89 with the default 65-point header and 132 with a 108-point one: the header height plus 24. A new document's root has 89 and 89 there, with the insertion point at the start of its empty main text.

In landscape the page and the paper rectangle are turned as a sheet turned to the left is (30, 31, 582, 761). Other papers (F5 legal, a4, b5, a4land, each once): US Legal 612 by 1008 with 54, 64, 954, 548; A4 595 by 842 with 31, 28, 812, 566; B5 499 by 708 with 3, 17, 705, 482; A4 landscape 842 by 595 with 29, 31, 567, 812.

The F5 Page Setup dialog left a Page Wrap Factor of 36 or 12 and a Ruler Reduction of 50 or 80 untaken: OK selected the field instead of closing the dialog, one run each. Both are in the range the dialog takes; the harness clicked in the field and deleted, which left a digit of the old number there, too much for it ([dialogs.md](dialogs.md), D3). Later experiments select the number with a double click.

### Block types

| Type | Content | Certainty |
|---|---|---|
| 0 | root | certain |
| 1 | index of text blocks | certain |
| 2 | text with inline formatting (below) | certain |
| 3 | index of the settings blocks | likely |
| 4 | colour table (below) | certain |
| 5 | style sheet: paragraph and character styles; contains the style names and ruler settings | partly |
| 6 | font table (below) | certain |
| 7 | *unknown* | — |
| 14 | a picture (PICT; "Picture records") | certain |
| 13, 15 | document settings | partly |

## Text (block type 2)

The text is stored as Mac OS Roman characters, paragraphs ending in a carriage return (0x0d) and a tab as 0x09. Bytes from 0xf0 up have special meanings:

| Byte | Meaning |
|---|---|
| 0xf0 | escape: the next byte's low four bits are the low four bits of a byte from 0xf0 to 0xff. Text characters from 0xf0 to 0xff (Apple logo, ¸, ˇ, ˙, ˚ in F3) and record fields are both escaped this way |
| 0xf3 | soft hyphen (Format ▸ Insert Soft Hyphen) |
| 0xf4 | footnote reference: where a footnote is anchored |
| 0xf5 | a new header starts here |
| 0xf6 | a new footer starts here |
| 0xf7 | end of a record |
| 0xfa | start of a table record (below) |
| 0xfb | a tab with a leader, in place of the tab: one byte follows, the character that fills the tab's room (a full stop in a menu's dotted lines), then 0xf7. A space is 0xca, the non-breaking one (LD1, [keyboard.md](keyboard.md)). WriteNow 2.2 has 0xfa for it |
| 0xfc | start of a paragraph format record |
| 0xfd | start of a field record |
| 0xfe | start of a picture record (below) |
| 0xff | start of a character format record |

Bytes 0xf1, 0xf2, 0xf8 and 0xf9 have not been seen.

**Table records** (Format ▸ Insert Table; T1, T1c, each variant once, 20 documents) are 0xfa, 28 bytes or one, 0xf7. A table stands between two paragraphs of the main text and starts a new block (the block flag above); the text after it, up to the next break, follows in the same block. Insert Table with the insertion point in a paragraph splits it there; in an empty paragraph, that paragraph stays before the table and an empty paragraph in Body Style follows it. The block holds a table record (first byte 1), then for each cell a cell record (first byte 2) followed by the cell's paragraphs, each ended by a carriage return, and last an end record of the one byte 0. Cells come row by row, left to right. Format records carry on from the text before into the cells and from cell to cell, as from paragraph to paragraph; after a cell record or the end record WriteNow writes the character record before the paragraph record, also for an empty paragraph. In a new table the first cell's paragraph is in Table Style; the paragraph after the table gets records for Body Style.

| Offset | Size | Meaning | Values seen |
|---|---|---|---|
| 0 | 1 | 1 table, 2 cell | |
| 1 | 1 | a cell's: 5 in a table just inserted, whose cells are then all chosen; 1 once a click elsewhere took that away (T1c), and in the cells chosen (spec/tables.md, "Choosing cells"); 0 in the others | 0, 1, 5 |
| 2 | 1 | 0 | |
| 3 | 1 | the fill, a colour table index: 7 white, 0 black (the heading cells of formats 6 and 8); a colour from the table palette's tool 8 is added to the colour table (T3b: index 8) | 0, 7, 8 |
| 4 | 8 | the lines along the cell's top, right, bottom and left edges, two bytes each: the style (0 none, 1 a line, 3 thick, 5 double, 0x11 dotted, 0xe1 a hairline; spec/tables.md, "The Borders dialog"), then 0 | 0, 1, 3, 5, 0x11, 0x21, 0x83, 0xe1 |
| 12 | 6 | 0 | |
| 18 | 8 | the cell's rectangle in points from the table's top left corner: top, left, bottom, right | |
| 26 | 2 | 0 | |

In the table record the rectangle is the table's: 0, 0, its height, its width, which its cells fill together (307 tables of T1 to T16). Its other fields are always the same: no state, white, no lines (310 tables). An earlier version of this page gave them meanings; those values came from the emulator's JIT ([harness/README.md](../harness/README.md), "Pitfalls").

**A table's own ruler.** The paragraph format record that holds at a table's record is the table's, not that of the paragraph after it: it says where the table stands ([tables.md](tables.md), "Where a table stands"). WriteNow writes one right before the table's record when the table's ruler is not that of the paragraph before it, and another after the cells for the paragraph below (T7, T18: 29 documents). WriteThen does the same. All 577 tables in 551 documents of the lab have the same record in force after WriteThen has read and written them; for 39 it was not that of the paragraph below. (The lab's 75 documents from elsewhere, 27 of them old ones, have no table.) WriteNow shows such files of WriteThen's with the table in its place, leaves them as they are when it closes them, but for the zeros at the end, and saves the same record again (T19: seven documents opened and closed, one of them twice, and four saved under another name).

Next cells overlap by a point, sharing the line between them: in a 2 by 2 table the cells are 0-234 and 233-467 wide and 0-22 and 21-43 high. A new table is as wide as the column allows: each of n columns is ⌈468/n⌉ points, the table n·⌈468/n⌉ − (n − 1) (2 to 8 columns: 234, 156, 117, 94, 78, 67, 59). A row is 22 points for a line of 16, 38 for two such lines (T1 cellret): 6 more than its text. The index entry's height counts the table's height and the lines after it (59 = 43 + 16). A damaged file can have a cell that ends before it begins, or left of the table; WriteThen puts its edges in order and gives it a width and a height of two points at least. What WriteNow does with it is not measured.

The cells the dialog's eight formats make are in [tables.md](tables.md). Cells need not cover the table: formats 7 and 8 leave the first column below the heading without cells in a table of three columns (T2 f7big, f8big).

**Field records** are 0xfd, one byte, 0xf7. The byte says what the field shows: 0 the page number (Format ▸ Insert Page #), 1 the date and 2 the time (Insert Date/Time… as Updating Marker; MK1, one document each), 3 the footnote number (at the start of a footnote). A date or time inserted as Fixed Text is plain text.

**Picture records** (Insert Document/Graphic… and Insert Horizontal Line…, [pictures.md](pictures.md); G1 to G3, H1, H2, each variant once) are 0xfe, 54 bytes, 0xf7, where the picture stands in the text:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 4 | 0 |
| 4 | 2 | the picture's own height in points |
| 6 | 2 | its own width |
| 8 | 8 | where it is drawn, scaled to fit: top, left, bottom and right in points from where the picture stands on the baseline; −60, 0, 0, 100 for a picture of 100 by 60 just inserted |
| 16 | 8 | its frame, the part that shows and takes room on the line, in the same way |
| 24, 28 | 4 each | how much it was scaled with the corner handle, down and across, as a fixed-point number of 16 and 16 bits: 1.4 after 100 became 140 (G3 corner), 0.7778 for a line of 468 made 364 (G3 line), else 1. WriteThen leaves them as they are |
| 32, 36 | 2 each | the left and the bottom of the first rectangle again (G3 inside, bottom, during) |
| 48 | 2 | 1 in every record seen, *unknown* |
| 50 | 2 | 14, the type of the picture's block |
| 52 | 2 | the picture's number: its entry in the settings table (below) |

The other bytes are 0. The corner handle changes both rectangles, the right and bottom ones the frame, and a drag of the picture itself the first rectangle (G3).

The settings table (block type 3) has, after its 8 entries, one more for each picture, and its count says 8 plus the pictures; the first picture's number is 8. An entry points at a block of type 14: 4 bytes that look like an address in the Mac's memory, 4 zero bytes, and then the picture as in a PICT file without the 512 bytes such a file starts with. Copies made with Copy and Paste share a number (G2 copy); the same file inserted twice gives two (G2 two). A picture deleted from the text kept its entry in a document saved in the same session.

### Character format records

Where the character formatting changes, a character format record is inserted: 0xff, fourteen bytes, 0xf7. It applies to the text after it, up to the next one. Text before the first record has the document's default format (Geneva 12, plain). A record can also stand right before a paragraph's end, without text of its own: in an empty paragraph in a new style (ST1 pnewcenter), after a footnote reference at a paragraph's end (V2c, V3, V4) and in empty table cells (T1).

The paragraph mark has a format of its own, that of the Return that was typed. Where typing at some place gets another format than what follows, two records stand there in a row, the first for what is typed and the second for what follows (E6, each variant once; `<bold>` a record, ¶ a paragraph mark):

- An empty line made bold, and left: `Alpha¶<bold><plain>¶Charlie¶`; "z" typed there later: `Alpha¶<bold>z<plain>¶Charlie¶` (leave, back). The same with 18 points (sizeleave, sizeback).
- Bold chosen between two words, a click elsewhere and back, "z": `Alpha <bold>z<plain>bravo¶` (word).
- Both records stand there also where the first is no different from the text before: `<bold>Alpha¶<bold><plain>¶Charlie¶` for an empty line made bold again after a bold one (sameprev). With one record alone, typing takes its format (samestay).
- Return typed in bold: `Alpha¶<bold>¶z¶` (return); then bold switched off and "z": `Alpha¶<bold>¶¶<plain>z¶` (returns).
- After a footnote reference at the end of the text the record gives the text's format back (E5 undonote), and after the number of a new note the 10 points typing there gets (E5 cellnote).

An empty line is as high as its mark, not as what would be typed there: 16 pixels with 18 points chosen (sizeleave), more only once "z" was typed. The core keeps both formats and writes both records.

Inside a record, a byte from 0xf0 to 0xff appears to be written as two bytes: 0xf0, then the low four bits. That is the simplest reading of the one example so far: the subscript shift of −4, `ff fc`, is stored as `f0 0f f0 0c`. Whether text characters from 0xf0 to 0xff (such as ˇ, the Apple logo) are escaped the same way is not yet tested.

The fourteen bytes of a format record:

| Offset | Size | Meaning | Values seen |
|---|---|---|---|
| 0 | 2 | font: index into the font table (0 = the first font) | 0, 1, 2 |
| 2 | 2 | size in points | 9, 12, 24; see below |
| 4 | 1 | style bits: 0x01 bold, 0x02 italic, 0x04 underline (single), 0x08 outline, 0x10 shadow, 0x20 condense, 0x40 extend | each alone, bold+italic = 0x03 |
| 5 | 1 | 0x80 strike thru | |
| 6 | 1 | underline kind other than single: 0x02 double, 0x04 thick, 0x08 gray, 0x10 charcoal, 0x20 dashed, 0x40 dotted | each alone |
| 7 | 1 | colour: index into the colour table | 0, 3, 8 |
| 8 | 2 | baseline shift in points, signed: up is positive ([pictures.md](pictures.md), "Raised and lowered text") | −27 to 27 |
| 10 | 1 | footnote character style, 0 for none | 0; 6 on a footnote reference, 5 on a footnote number |
| 11 | 1 | character style made with New…, 0 for none | 8 on text in Character Style-1 (CS1) |
| 12 | 1 | the paragraph style of the text | 1 Body, 2 Header, 4 Footnote |
| 13 | 1 | 0 | |

**Sizes.** The menus and ⌘K make no size over 127 (BS1 largest). A file can have any, as a damaged one may: WriteNow shows, prints and keeps 128, 129, 200, 255 and 256 points as they are, and shows and prints 300 and 1000; a line of two letters in 24,950 points takes 105 points on paper (BS1 big, huge). A paragraph of more than 17,000 letters in 24,950 points it does not open: "That operation can't be completed because a resulting paragraph would be too tall.", and then WriteNow stops with an error of type 3 (BS1 damaged). Each document was opened three times, with the same outcome. WriteThen keeps the sizes that a page can hold. A larger one, which only damage can bring about, it takes for 127: on US Letter those over 473 points, taking a line to be a third higher than its size and no letter wider than that. Nothing up to 127 is touched, however small the page is.

The QuickDraw style bits are those of the classic Mac OS `Style` type, which suggests WriteNow kept the system's own text style and added a byte for strike thru and one for the extra underline kinds.

### Paragraph format records

A paragraph whose ruler was changed starts with a paragraph format record: 0xfc, eighteen bytes, two bytes per tab stop, 0xf7. A paragraph whose ruler was never touched has no record and follows its paragraph style (Body Style in a new document's main text, Header or Footer Style in a header or footer). In the index of the headers and footers, and in that of the footnotes, records also hold from one text to the next: a new footer after the default header and footer has none, as it is like the default footer, while a new header there has both, naming Header Style (F3 header, footer). In an old manual with fourteen headers only the first has records, and WriteNow shows the others like it (O2, BatchPrint_Manual). Clicking the ruler's left-alignment button in a left-aligned paragraph is enough to write a record with the same values as the style. Choosing Header Style from Custom ▸ Paragraph Styles writes a record with style 2 and the style's centred alignment, followed by a character format record with paragraph style 2.

A paragraph format record holds for the paragraphs after it until the next record, as a character format record does. In F3 "returnafter", a paragraph with a moved left margin was ended with Return and a second one typed: the file has one record, before the first paragraph, and the screen shows both paragraphs indented. Pressing Return at the start of such a paragraph ("inherit") likewise leaves the record before the new, empty first paragraph.

| Offset | Size | Meaning | Values seen |
|---|---|---|---|
| 0 | 1 | paragraph style number | 1 Body, 2 Header, 4 Footnote |
| 1 | 1 | 0 | |
| 2 | 2 | left margin, points from the left paper edge | 72, 108 |
| 4 | 2 | right margin, points from the right paper edge | 72, 108 |
| 6 | 2 | first-line indent, points from the left paper edge | 72, 108 |
| 8 | 2 | line spacing in points | 15, 16, 17 |
| 10 | 6 | 0 | |
| 16 | 1 | alignment in the low bits: 0 left, 1 justified, 2 centred, 3 right; 0x80 = fixed line spacing (clear: flexible) | 0, 1, 2, 3, 0x80 |
| 17 | 1 | 0 | |
| 18 | 2 per tab | tab stop: position in points × 4, plus the kind in the low two bits: 0 left, 1 centre, 2 right, 3 decimal | |

The tab stops are in order of position; the record ends after the last one. Removing a tab stop (dragging it off the ruler) leaves it out. All three margins are measured from the paper edge, as on the ruler, so a new document's 1-inch margins are 72, 72, 72. The ruler's two line-spacing buttons make the spacing one point smaller and one point larger.

WriteNow's RTF export writes Condense as `\expnd-4` and Extend as `\expnd4` (one point less or more letter spacing), superscript and subscript as `\up8` and `\dn8` (4 points), dotted underline as `\uld`, double as `\uldb`, and the thick, gray, charcoal and dashed underlines as plain `\ul`. It writes fixed line spacing as a negative `\sl`. For a one-paragraph document whose left or right margin was moved, it moves the page margin (`\margl`, `\margr`) instead of writing `\li` or `\ri`, and gives the tab stops relative to that margin; how it chooses the page margin when paragraphs differ is not yet known.

## Tables

The font table, the colour table and the style sheet share one layout. After the block header comes the number of entries (4 bytes), 4 zero bytes, and an index with 8 bytes per entry: 4 bytes of flags (0x00 for fonts; 0x03, and 0x01 for the last entry, for colours; 0x02 for styles; meaning *unknown*), then the entry's offset, counted from the start of its own index entry. The entries follow the index, each padded to a multiple of 4 bytes.

## Style sheet (block type 5)

A table (layout above) with one entry per style, the entry's position being the style's number. In a new document entries 0 and 1 point at the same record. The records of a new document's style sheet, the same in all 41 F1 and F2 documents:

| Number | Kind | Based on | Name |
|---|---|---|---|
| 0, 1 | paragraph | — | Body Style |
| 2 | paragraph | 1 | Header Style |
| 3 | paragraph | 1 | Footer Style |
| 4 | paragraph | 1 | Footnote Style |
| 5 | character | — | Footnote Number Style |
| 6 | character | — | Footnote Reference Style |
| 7 | paragraph | 1 | Table Style |

The names come from WriteNow's menus and RTF export; only Table Style's name is stored in the file. In the table's index the entries of styles 0 to 6 have flags 0x02000000, Table Style's 0x04000000, and a style made with New… 0 (ST1, ST2); what the flags mean is *unknown*. A style record:

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 1 | 0x30 paragraph style, 0x10 footnote character style, 0x20 character style made with New… |
| 0x01 | 1 | the ⌘ Key: 0 for None, the digit for ⌘5 to ⌘0 ("5", ST4 cmdkey), the capital letter for ⇧⌘M, ⇧⌘Q, ⇧⌘S, ⇧⌘V ("M", ST4b keyshift; "V", ST12 shiftu), 0xe0 and its number for a function key (0xe5 for F5, 0xe6 for F6, 0xec for F12: ST12) |
| 0x02 | 1 | number of the style it is based on (0 = none) |
| 0x03 | 1 | the style for the next paragraph ("Next paragraph use"); the style's own number for This Style (ST4 nextuse: Header Style's 2; the style's own number in every other record seen). The style's own number is its place in the table |
| 0x04 | 1 | 7 for Table Style, 0 for the others; meaning *unknown* |
| 0x0c | 4 | character attributes the style sets itself (bit mask, below) |
| 0x10 | 4 | character attributes the style defines: all in a paragraph style, in a character style those it sets itself and those its base defines (bit mask, ST8) |
| 0x14 | 2 | paragraph attributes the style sets itself (bit mask, below) |
| 0x16 | 2 | paragraph attributes the style defines (bit mask, *likely*) |
| 0x1c | 2 | offset of the name in the record, 0 when the name is not stored (WriteNow's own styles but Table Style) |
| 0x1e | 2 | offset of the character part (0x24; after the name in a style made with New…) |
| 0x20 | 2 | offset of the paragraph part (0x34; after the character part in a style made with New…), 0 for a character style |

No command of WriteNow makes a ring of styles based on each other (spec/dialogs.md, ST13), but a damaged file may hold one. WriteNow opened a document whose styles One, Two and Tre were each based on another of the three (ST13 ringfile, twice): its paragraph stayed in Tre, and Body Style could be edited, but neither the Paragraph Styles submenu nor Edit/Delete Style listed the three. WriteThen reads the first of a ring as based on none, and so too a style based on a number that has no style or on one of the other kind. None of the 6,966 documents in the lab has one like that.

The character part has the fields of a character format record from font to baseline shift: font, size, style bits, strike thru, underline kind, colour, shift. The paragraph part is a length (2 bytes) and then the fields of a paragraph format record, with 0 where the record has the style number, and the tab stops ended by two zero bytes.

A style made with Paragraph Styles ▸ New… (ST1, ST2: four documents) has its name first, at 0x24, as a Pascal string; the character part follows at the next multiple of 4 (0x38 for the 17 characters of "Paragraph Style-1"), and the two bytes before it held 0x20 0x90 in every such style, left over from memory. Its masks are those of Body Style (it sets and defines everything), it is based on no style, the byte at 0x04 is 0 ("Next paragraph use: This Style"), and the paragraph part's byte where a paragraph record holds the style number, 0 in WriteNow's own styles, is the style of the paragraph it was made from: 1 in these four, 8 in one made in a paragraph in Paragraph Style-1 (ST12 twokeys); a style based on another has the byte of its base there, also when it gets another base (ST5, ST13: 1 in a style based on one with 1, 9 after it was based on one with 9), and keeps it when it is based on none again (ST13 tonone). The core writes all records like these, with zeros for the two left-over bytes, and gives back the style sheets of the ST1 and ST2 documents otherwise byte for byte.

A character style made with Character Styles ▸ New… (CS1, five documents) starts with 0x20 where the paragraph styles have 0x30 and the footnote character styles 0x10. Like a new paragraph style it has its name first, at 0x24, and the two left-over bytes after it; its character part follows at 0x38, the paragraph part's offset is 0, and both character masks are 0xff807ef0 (it sets everything), the paragraph masks 0. The six bytes after its character fields are fe 80 7e 00 00 00, where a paragraph style's are ff 80 7e 00 00 00 and the footnote styles' zeros.

Unused numbers are used again. A style made with New… after Body Style was edited took the first of the five numbers that had left unused (8; ST8 editnew), and one made after Character Style-1 was deleted took its number (delnew). Editing Body Style five times left five unused numbers, not 25 (editmany). So WriteNow seems to need the numbers only while it edits.

Add to Style and Import Styles… leave unused numbers too (ST4, ST4b). Add to Style leaves as many as Edit… for a paragraph style (two for Header Style, ST4 addsize) and two for Character Style-1, based on none (ST4 addchar). Import Styles… gives every style of the source document a number after the document's own: the styles it adds take the first of them (ST4 import: Character Style-1 8, Imported 9; added in their names' order, or the reverse of the source's), and each style that replaced one of the same name leaves its number unused (seven for WriteNow's own styles in ST4 import, eight with "Imported" in ST4b importclash). A record rewritten so has its name first (Table Style).

Of the six bytes after the character part's fields the first three are the styles the style turns off, in the form of the format's own three style bytes (style bits, strike thru, underline kind); the others are zeros or left over from memory.

- A paragraph style and an opaque character style have the complement of their own styles. Its second and third byte are 80 7e, the bits the mask below has for Style, when the style's format came from the text: fe 80 7e for a bold character style (CS1), fc 80 7e for bold italic (ST4 addchar), fe 80 7e in Body Style and the styles based on it once Body Style was bold through Add to Style (ST5 pfollow). They are the full complement when a style was chosen from the Style menu in the dialog of a style based on none: fe ff ff for bold (ST7 opaque; tbody: fd ff ff in Body Style made italic and in the styles based on it). A character style based on another has the form of its base (ST5 cbase, ST8 based).
- A transparent character style has zeros (ST7, twelve documents), also when it is bold or struck through itself, and so do the footnote character styles.

In a character style the Affects boxes set both character masks (ST8): without Size both are 0xff807eb0, with no box checked 0, and one that sets only Style (0xff807e00), based on that style without Size, defines 0xff807eb0.

The "sets itself" masks are the dialog's Affects check boxes (ES4: Header Style's dialog with one box clicked, then OK; each of the eleven boxes once, in its own document). Header Style sets only Alignment (0x0100); clicking a box added its bits, and clicking Alignment cleared 0x0100:

| Box | Mask | Bits |
|---|---|---|
| Font | character | 0x00000080 |
| Size | character | 0x00000040 |
| Style | character | 0xff807e00 |
| Color | character | 0x00000020 |
| Super/Sub | character | 0x00000010 |
| Left Margin | paragraph | 0x8000 |
| First Line Indent | paragraph | 0x2000 |
| Right Margin | paragraph | 0x4000 |
| Alignment | paragraph | 0x0100 |
| Line Spacing | paragraph | 0x1200 |
| Tabs | paragraph | 0x0080 |

Together they make Body Style's masks, 0xff807ef0 and 0xf380. A twelfth document checked Size and then chose Size ▸ 18 in the dialog: Header Style's size became 18 (ES4 size18).

A deleted style leaves its number unused: the entry's flags are 0x80000000 and its offset points just past the table's last record (ES1, ES2). Editing a style with Edit… and OK also leaves unused numbers after the others: five after Body Style, on which four styles are based (five documents), two after Header Style or Table Style, on which none is (seventeen), three after a style with one based on it and another based on that one (ST13 moved, tonone), none after Cancel. The core adds one for the style and one for each based on it, but two at least, which fits all of them.

An edit writes the records of the edited style and of the styles based on it anew, and such a record has its stored name first, as a new style's: Table Style's name moved from the end of its record to 0x24 when Body Style or Table Style itself was edited, and stayed at the end when Header Style was (ES1, ES2, ES3). After an edit the last two of the six bytes after a paragraph style's character fields, and the two bytes at the end of its paragraph part, held left-over values (03 e6, 2f f0, 01 46) where they were zeros before. With those bytes masked, the core writes the style sheets of all 26 ES1-ES4 documents back byte for byte.

A paragraph in a style has a paragraph format record with the style's number, and its character format record holds the number at offset 12 too (ST1: 8 for Paragraph Style-1). When a style is chosen from the menu, every paragraph it changed starts with both records, also where the one before has the same (ST1 papply).

What the masks suggest: Header and Footer Style set only alignment (centred), with paragraph mask 0x0100; Footnote Style sets only the size (10 point), with character mask 0x40; the two footnote character styles set size and superscript (9 or 10 point, 4 points up), with mask 0x50; Table Style sets the margins (4, 4, 4 points) and no tab stops, with paragraph mask 0xe080. Body Style defines everything (0xff807ef0 and 0xf380).

## Font table (block type 6)

Per font an entry with the classic Mac font family number (2 bytes; Geneva 3, Times 20), four *unknown* bytes that differ per font, and the font's name as a Pascal string (a length byte, then the characters). The first font of a new document is Geneva. A font is added at the end when it is first used; format records refer to fonts by their position in this table, as the RTF export's `\f` numbers do.

## Colour table (block type 4)

Per colour an entry of 16-bit red, green and blue, 2 zero bytes, and the colour's name as a Pascal string (empty for the eight classic colours). A new document has the eight classic QuickDraw colours in this order: black, red, green, blue, cyan, magenta, yellow, white, the same eight that begin the RTF export's colour table. A colour picked from the Color palette that is not among them is added at the end; dark red from the palette was stored as (0xaaaa, 0, 0) with the name "Chili Pepper". Format records refer to colours by their position in this table.

## What WriteNow checks when it opens a document

Experiment F4 (each variant run once) writes copies of a saved one-line document ("Alpha bravo charlie.", F1's plain) changed in one way each to the Mac's shared volume, opens them with File ▸ Open in a freshly started WriteNow, and saves what it shows as text.

| Copy | Opens? |
|---|---|
| unchanged | yes |
| the second header field (offset 4) of every block set to 0 | yes, the same text |
| the third header field (offset 8) of every block set to 0 | yes, the same text |
| cut at the end of the last block, without the zeros up to 4096 bytes | yes, the same text |
| the root's pointer to the previous root set to zeros | yes, the same text |
| one letter of the text changed, nothing else | yes, with the changed letter: no checksum covers the text |
| unchanged, but with file type `TEXT` | opened as a text file: WriteNow first asks whether the text file has line breaks inserted (Cancel, Yes, No) |

So a writer may leave the second and third header fields at 0, the previous-root entry empty, and the file unpadded. WriteNow goes by the file type, not by the signature, to tell its own documents from text.

## What a writer must write (F6)

Experiment F6 (each variant run once, the five that failed at first run again after the writer was changed) has WriteNow open documents that WriteThen wrote (`core/src/wn_write.rs`): rewrites of 16 documents from F1 to F3 with character and paragraph formats, colours, fonts, tabs, a page number field, characters from 0xf0 up, soft hyphens, two paragraphs, a header, a footer and footnotes. WriteNow opened all of them and saved them back with the same text and formatting (the core's `lab_f6_opened_in_writenow` test compares). The writer gives the file the shape of a new document saved once, with the values above.

What it needs:

- The main text's index entries for footnotes, headers and footers (see "Attached stories"); without them WriteNow stopped the Mac.
- The root's tail: with all of it set to zeros except the end of the chain, WriteNow said "Unexpected error #-21 occurred while reading or writing the disk" and opened nothing, also when the selection was kept. Zeros in one part at a time, then in one field at a time (each once), found the five fields WriteNow needs: the second 72 at 0x12e, the page height at 0x136, the page width at 0x138, the number of columns at 0x168, and the 0x8000 at 0x1d6. With any of these at zero it gave error −21. All of 0xbc to 0x10f, the header and footer heights, the first 72 at 0x12c, 0x130 to 0x135, 0x13a to 0x143, the column width at 0x16a, 0x18a, 0x1b6 and 0x1c2 could each be zero.

Other readers may need more. libmwaw (used as a black box) did not read the writer's files ("Parse Exception") until the root's second header field held the root's own offset, as in the root of a document WriteNow has saved; that one field was enough. With it, libmwaw reads the same text from the writer's version of each of the 72 F1, F2, F3 and F5 documents as from WriteNow's (the core's `lab_libmwaw_reads_written` test). Setting every block's second field to its offset plus 0x10000 did not help.

Experiment F7 (19 variants, each once) did the same with pictures, horizontal lines and raised text: eleven documents of G1 to G3, H2, L10 and MK4 read and written again, and eight made by WriteThen from the keys and clicks of G2, G3, H2 and L10. WriteNow opened every one and saved the same main text, pictures and frames included (`lab_f7_pictures_opened_in_writenow`), and printed the pictures at the same places.

**The mark of a new document (MG5).** WriteThen first wrote 0xff00 at 0xfa and 0x1c2 of the root, as a new document has them. WriteNow opened such a file, but when its window was closed, without any change to the text, the file was gone from the disk (ours, three runs of three; the Open dialog no longer listed it). With 0 at both it is still there (mended, three of three), and so it is with 0 at 0xfa only (fa, once), but not with 0 at 0x1c2 only (c2, once). A document WriteNow had saved itself was deleted too once the mark was put in it (theirsff, once). It takes a file with that mark for the one it makes itself behind a new, untitled window, which it throws away. The previous root's entry has nothing to do with it: a file with the mark and a previous root was deleted (prev, once), one of WriteNow's own without a previous root was not (theirs0, once). A merge closes the documents it includes, which is why INCLUDE found a file of WriteThen's only once ([merge.md](merge.md)). A WriteNow 2.2 document that WriteThen wrote stays (older, once): WriteNow opens it as a new document beside it, and only that one goes.

**What else differs** between the root WriteThen writes and the one WriteNow wrote for the same document, compared word by word for 14 documents (F1 to F3, F5, F9, G3, ST8, T1, WP1):

| Where | What | Why it does no harm |
|---|---|---|
| 0x04 | no previous root | nothing to revert to; F4, MG5 theirs0 |
| the slots, 0x1ca to 0x1d5, 0x18e, 0x1a2 | offsets | the blocks lie elsewhere |
| 0x8c to 0xb7, 0xd6 to 0xdd, 0xf0, 0xfc, 0x169, 0x1b4 | WriteThen writes what a new document has, 0 | addresses in the memory of the Mac that saved the file and *unknown* numbers. WriteNow opened files with 0 there in F4, F6, F7 and MG5, and where a document of WriteThen's was saved again it wrote some of those zeros back (0xf0, 0xfc: WP1) and opened that too |
| 0x14e, 0x152 | 0 where the heights of header and footer are not set | 0 in 342 documents that WriteNow saved; those with a set height have it there (HB2) |
| 0xee | 0; 0xff00 or 0x00ff in some documents saved with something selected | 0 in 184 of 268 of those |
| 0x192 to 0x19d, 0x1a6 to 0x1b1 | the insertion point's place on the page and its line's height are not worked out | WriteNow wrote the right ones when it saved the file again (WP1) |

**Set heights of header and footer (HB2).** WriteThen first wrote 0 at 0x14e and 0x152 also where Page Setup sets the heights. In WriteNow such a document had no header and no footer, its text began at the paper's top, and Page Setup showed 0 for both (a document with a header, a footer and thirty paragraphs, with the measures of the lab's fonts and without: each from two fresh boots). With the heights there too, 93 and 129 points, both were right and Page Setup showed 1.29 and 1.79 inches. All 13 documents with a set height that came right out of WriteNow's Save have the same numbers in both places. Where WriteNow has laid a document out with 0 it saves 1 point as the height, so the loss lasts.

**The sheet in the print record (HB2).** WriteThen first wrote US Letter's `iPageV` and `iPageH` for every paper, and WriteNow refused Print Preview of A4, A5 and Legal (two fresh boots each) and of A4 in the format of version 2.2 (once). With the sheet's own numbers it opened: A4 twice, from RTF too, A5 and Legal twice, version 2.2's A4 once. Print did the same with A4: the alert before, its dialog after (once each). Six bytes of the driver's own at the record's end (0x5a of the block) matter as well: a file with zeros there brought the same alert.

WP1 had WriteNow open eight of its own documents that WriteThen had read and written again, saved with the window and the selection in different places and views (each once). It showed the same as with its own file, and what was typed came in the same place. Typing at the start of a centred bold paragraph after a plain one, before a bold word and below a table gave what it gives in WriteNow (ours-second, ours-run, ours-table, each once).

What it does not need: the print record (all zeros opened), the heights in the index blocks (zeros opened), the six bytes after a paragraph style's character fields (zeros opened), and the header fields and padding F4 tested. With the scroll position at 0, the window opened at the top of the page instead of at the text.

## The characters Mac OS Roman lacks (WriteThen's own)

This section is not about WriteNow. The text of a document is Mac OS Roman, and today's users type and paste other characters: ł, →, Cyrillic, emoji. WriteThen writes a `?` for each in the text, which is what WriteNow shows, and beside it a record of what they are, in a block that nothing points at (see "Blocks" above for what WriteNow does with it). A program that reads WriteNow documents can put the characters back with it; one that does not know it has the question marks.

One character in the text is one code point: a family emoji of five code points is `?????`. In the fonts Symbol and Zapf Dingbats, a sign that the font has gets the byte that shows it there, so that WriteNow shows an α as an α. The Euro is the byte 0xdb, which was ¤ when WriteNow was made. The record has both of these too.

The block has type 0x5754 ("WT") and stands just before the root, after all that it describes. It is there only if the document needs it. A reader looks for it by its first sixteen bytes, in the chain of blocks from 0x30. Its content:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 16 | the ASCII text `WriteThenUnicode` |
| 16 | 4 | version: 1. A reader leaves another version alone |
| 20 | 4 | CRC-32 (that of ZIP and PNG files) of all that follows. A reader leaves a record alone where it is wrong |
| 24 | | for each block of the file that has such characters: |

| Size | Meaning |
|---|---|
| 4 | the offset of that block in the file |
| 4 | the length of its content, without its header |
| 4 | CRC-32 of its content |
| 4 | the number of runs, which follow |

A **run** is a stretch of such characters, one after another:

| Size | Meaning |
|---|---|
| 4 | where the first one's byte is in the block's content |
| 2 | how many bytes the characters take here |
| | the characters in UTF-8. Each belongs to the byte after the one before it |

A character that the text has as two bytes, with the escape 0xf0, has a run of its own, at the escape. A run has at most 1000 characters. Runs are in order. The blocks are text, the font table and the style sheet: names have such characters too, and so have the characters that fill tabs (0xfb).

**Reading it.** WriteNow may have changed the document since, and leaves the record as it is. So a reader takes a block's characters only where a block is at that offset with that length and checksum, and a character only where the byte can stand for it: `?`, 0xdb for the Euro, a sign's byte. It refuses what a program keeps for itself, for WriteThen U+E000 to U+E003 and U+E010 to U+E10F.

A block that WriteNow changed is written anew, behind the record, and there the record no longer says which `?` was what. The old block is still in the file. WriteThen looks up each paragraph of the new block in the blocks before the record, by its bytes without the formats: if there is one with the same bytes, it has its characters again. That goes only for a paragraph with at least eight other characters, and not if two old ones differ just in what the question marks were, so a `?` typed in WriteNow is taken for something else only in a paragraph that is, all of it, like one that was there. A font's or a style's name comes back if the entry with the same number still has the same bytes. What is left is a `?`: in the paragraphs changed in WriteNow, and in short ones in the same block.

UC1 is the measurement: a document with such characters in the main text, a table's cell, a header, a footnote and a style's name, opened in WriteNow 4, closed, changed in several places, saved, saved under another name, reverted, put into another document and merged, each at least twice from a fresh boot. It opens with question marks and nothing else out of the ordinary, and it is in its place after closing.

## The space between paragraphs (WriteThen's own)

This section is not about WriteNow either. A paragraph in WriteThen can have space above and below it, as in Word; WriteNow has no such thing, and shows the document without. The space is in a second block of type 0x5754, behind that of the characters if there are both, just before the root. It is there only if a paragraph, a table or a style has space, and all that comes before it is as it would be without: the text, its records and the heights in the index blocks do not count the space. What does count it is a table's and its cells' rectangles, which are as high as the text in them, and the heights of header and footer. A reader finds the block by its first sixteen bytes. Its content:

| Offset | Size | Meaning |
|---|---|---|
| 0 | 16 | the ASCII text `WriteThenSpacing` |
| 16 | 4 | version: 1. A reader leaves another version alone |
| 20 | 4 | CRC-32 of all that follows. A reader leaves a record alone where it is wrong |
| 24 | | for each block of the file that has such space: |

| Size | Meaning |
|---|---|
| 4 | the offset of that block in the file |
| 4 | the length of its content, without its header |
| 4 | CRC-32 of its content |
| 4 | the number of runs, which follow |

A **run** is a stretch of paragraphs with the same space, 14 bytes; runs are in order:

| Size | Meaning |
|---|---|
| 4 | the number of the first one, from 0 |
| 4 | how many they are |
| 2 | the space above, in twips (twentieths of a point), 31 680 at most |
| 2 | the space below |
| 2 | flags: bit 0, none between it and a paragraph of the same style |

The blocks are text and the style sheet. In a text a number counts the paragraphs, by their returns (0x0d), and the tables, by the record 0xfa that begins one, in the order they are in; a cell's paragraphs come after their table's number. A table has space as a paragraph has. In the style sheet it is the style's number, as in its index. What is not in a run has no space.

**How much there is.** Between two paragraphs there is the larger one of the space below the upper and the space above the lower, in whole points; with "none between paragraphs of the same style" a paragraph's own does not count next to one of its style. Where a page or a column begins there is none, but for the first page of the text; above the first and below the last paragraph of a cell, a header, a footer or a footnote there is all of it. So the formats of Word have it (ECMA-376 part 1, 17.3.1.33; [MS-DOC] sprmPFContextualSpacing), and so LibreOffice lays such documents out (.docx files made for each of these cases, as a black box; at the top of a page as for those of Word 2013 and later). One case differs: between two footnotes LibreOffice has the larger one, WriteThen both.

**Reading it.** A text that is still where it was, with the same length and checksum, has its space by the numbers. One that WriteNow wrote later stands behind the record. Its paragraphs are compared with those of the texts before the record, without their formats:

- A paragraph whose text is there once, then as now, has its space, and so have those beside it for as long as they too are the same. So other fonts and rulers for all of the text change nothing.
- What stands between two such paragraphs was changed there. If they are as many as there were, each has the space of the one in its place; if they are more or fewer, they have the space that all of those had, if it was one and the same.
- Another one has the space that all paragraphs with the same text had.
- What is left is new. It has the space of the one above if that is in the same style, as Return in WriteThen gives it, or that of its style.

A style has its space again if there is one with its number and its name in the later style sheet. What is lost: the space of a paragraph that was joined with another, or that came in the place of several with different space; that of a changed paragraph in a text where nothing else is there only once, as in a header of empty lines and one with words (UC2 header); and all of it in a document that WriteNow makes new, such as one that this one was put into.

WriteNow makes a cell's row and a header as high as their text is without the space (UC2 header: a header band of 71 points became 65). When WriteThen opens a document with such space it makes rows, headers and footers higher that are too low for it.

UC2 is the measurement: a document with such space in the main text, around a table and in its cells, in a header, a footnote and a style, and with characters that Mac OS Roman lacks, so that it has both records. It was opened in WriteNow 4, closed, changed in several places (at the end, in the first line, a paragraph parted, two taken out, in a cell, in a header, another font and another alignment for all of it), saved once and three times, opened and saved again, saved under another name, closed with *Compact* checked, reverted, put into another document, and as WriteNow 2.2 opened, each twice from a fresh boot. WriteNow showed it as a document without space, and nothing else was out of the ordinary; both times gave the same pictures, and WriteThen read the same from both files. Each paragraph that had not been changed had its space, and so had the changed ones, but for the header's. Both records were in their places after closing, byte for byte, in every file but the new documents (insert, olderlook), which have none.

## Cross-check

The text that `core/examples/wn2rtf --text` reads from each of the 41 F1 and F2 documents equals the output of libmwaw's `mwaw2text` for the same file (libmwaw used as a black box, as the ground rules allow).

## Left out

What is left here changes nothing for a user: WriteThen reads the documents that have it, and WriteNow opens what WriteThen writes, in every experiment that starts from a document of WriteThen's.

- When WriteNow splits a typed text without breaks over several blocks before it gets too tall. H2's document of 24 horizontal lines, two pages long, had its main text in two, the second one's entry without the break bit. WriteThen reads any number of blocks.
- Paragraph format record bytes 10 to 15 and 17: always 0 so far.
- Why WriteNow cuts off what follows the last block in a file of WriteThen's and not in one of its own that was copied while open: WriteThen's files have nothing there now.
- The meaning of the block header's second and third fields (WriteNow does not need them, F4), block type 7, root slots 3 and 9, the picture record's three words of 1 and the first four bytes of a picture's block: WriteNow opens what WriteThen writes without them.
- What *Compact* changes. A document of 3917 bytes, a third of it old blocks, was the same with it and without (UC1 compact, edit), and WriteThen always writes a whole new file.
