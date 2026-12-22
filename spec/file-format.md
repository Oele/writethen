# WriteNow 4 file format

What documents saved by WriteNow 4.0.2 contain, worked out by saving documents that differ in one property at a time and comparing them byte by byte, with WriteNow's own RTF export of the same document as a cross-check. Experiment F1 covers character formatting, F2 paragraph formatting; each variant was saved once with a correct result (runs where the harness had gone wrong, for instance by losing typed text, were repeated). Nothing here comes from WriteNow's code or from other descriptions of the format. Certainty is stated per item; *unknown* marks bytes whose meaning is not yet clear.

All numbers are big-endian. Offsets are from the start of the data fork. WriteNow documents have file type `nX^2` and creator `nX^n`, and no resource fork.

## Container

A WriteNow document is a small store of blocks with a root that says which blocks are current. Saving writes changed parts as new blocks and a new root, and leaves the old blocks in the file.

### File header

| Offset | Size | Meaning |
|---|---|---|
| 0x00 | 8 | the ASCII signature `WriteNow` |
| 0x08 | 4 | `00 02 00 01`, presumably a format version |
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

The data fork is longer than the chain: every small document seen so far had exactly 4096 bytes, zeros after the last block.

The blocks a new document starts with sit in the same place in every document: the first root at 0x30, then the default header, footer and main text, their index blocks, and the settings, colour, style and font blocks, up to 0x78b. Blocks written by a save follow; the last block written is the new root.

### The root (block type 0)

The root's content begins with an entry (flags, offset, length) that points at the previous root (offset 0x30 in every saved document so far), 8 zero bytes, and then, at offset 0x14, ten **slots** of 12 bytes: flags, offset, length. Flags with bit 0x80000000 set mark an unused slot. What the slots point at:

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

After the slots the root holds document settings not yet worked out, among them values that look like the page size in points and copies of in-memory addresses.

### Index blocks (block type 1)

Entries of 16 bytes: flags, the offset and length of a block, and a number that matches the height in pixels of the text it points at (16 for one line of 12-point Geneva with 16-point spacing, 18 for a line with a superscript, 64 for a header of four empty lines). Flags with bit 0x80000000 set mark an unused entry; such entries keep stale offsets. The other flag values seen, 0x40000000, 0x60000000 and 0x64000000, are not understood. The main-text index of every document so far had one entry in use; whether a long text is split over several blocks, listed in order, is not yet known.

Block type 3 holds a smaller table of 12-byte entries pointing at block types 15 (what looks like a printer record: resolution 72 × 72 and the paper rectangle) and 13.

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
| 13, 15 | document settings | partly |

## Text (block type 2)

The text is stored as Mac OS Roman characters, paragraphs ending in a carriage return (0x0d). Formatting is stored in **records** inserted in the text: a start byte, the record's fields, and the byte 0xf7. Two kinds are known: 0xff starts a character format record, 0xfc a paragraph format record.

### Character format records

Where the character formatting changes, a character format record is inserted: 0xff, fourteen bytes, 0xf7. It applies to the text after it, up to the next one. Text before the first record has the document's default format (Geneva 12, plain).

Inside a record, a byte from 0xf0 to 0xff appears to be written as two bytes: 0xf0, then the low four bits. That is the simplest reading of the one example so far: the subscript shift of −4, `ff fc`, is stored as `f0 0f f0 0c`. Whether text characters from 0xf0 to 0xff (such as ˇ, the Apple logo) are escaped the same way is not yet tested.

The fourteen bytes of a format record:

| Offset | Size | Meaning | Values seen |
|---|---|---|---|
| 0 | 2 | font: index into the font table (0 = the first font) | 0, 1, 2 |
| 2 | 2 | size in points | 9, 12, 24 |
| 4 | 1 | style bits: 0x01 bold, 0x02 italic, 0x04 underline (single), 0x08 outline, 0x10 shadow, 0x20 condense, 0x40 extend | each alone, bold+italic = 0x03 |
| 5 | 1 | 0x80 strike thru | |
| 6 | 1 | underline kind other than single: 0x02 double, 0x04 thick, 0x08 gray, 0x10 charcoal, 0x20 dashed, 0x40 dotted | each alone |
| 7 | 1 | colour: index into the colour table | 0, 3, 8 |
| 8 | 2 | baseline shift in points, signed: +4 superscript, −4 subscript, 0 normal | |
| 10 | 2 | 0 | |
| 12 | 2 | 0x0100 in every record seen | |

The QuickDraw style bits are those of the classic Mac OS `Style` type, which suggests WriteNow kept the system's own text style and added a byte for strike thru and one for the extra underline kinds.

### Paragraph format records

A paragraph whose ruler was changed starts with a paragraph format record: 0xfc, eighteen bytes, two bytes per tab stop, 0xf7. A paragraph whose ruler was never touched has no record and follows its paragraph style (Body Style in a new document). Clicking the ruler's left-alignment button in a left-aligned paragraph is enough to write a record with the same values as the style.

| Offset | Size | Meaning | Values seen |
|---|---|---|---|
| 0 | 1 | 1 in every record seen; perhaps the paragraph style | 1 |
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

## Font table (block type 6)

Per font an entry with the classic Mac font family number (2 bytes; Geneva 3, Times 20), four *unknown* bytes that differ per font, and the font's name as a Pascal string (a length byte, then the characters). The first font of a new document is Geneva. A font is added at the end when it is first used; format records refer to fonts by their position in this table, as the RTF export's `\f` numbers do.

## Colour table (block type 4)

Per colour an entry of 16-bit red, green and blue, 2 zero bytes, and the colour's name as a Pascal string (empty for the eight classic colours). A new document has the eight classic QuickDraw colours in this order: black, red, green, blue, cyan, magenta, yellow, white, the same eight that begin the RTF export's colour table. A colour picked from the Color palette that is not among them is added at the end; dark red from the palette was stored as (0xaaaa, 0, 0) with the name "Chili Pepper". Format records refer to colours by their position in this table.

## Cross-check

The text that `core/examples/wn2rtf --text` reads from each of the 41 F1 and F2 documents equals the output of libmwaw's `mwaw2text` for the same file (libmwaw used as a black box, as the ground rules allow).

## Open questions

- The block header's second and third fields, block type 7, root slots 3 and 9, the flag values of index entries.
- What *Compact* changes: presumably it rewrites the file without the old blocks.
- Whether text characters 0xf0–0xff are escaped like bytes in a format record.
- How long texts are split over several blocks, and how the index finds them in order.
- Paragraph format record bytes 0 to 1 and 10 to 17: expected to hold the paragraph style, page breaks and the keep-together settings of the Format menu.
- The style sheet's record layout (block type 5); its Body Style holds the same 72, 72, 72, 16 and tabs 432, 576, 1728 as a paragraph format record.
- Headers, footers, footnotes, tables, pictures, page breaks.
