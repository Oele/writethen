# WriteNow 4 file format

What documents saved by WriteNow 4.0.2 contain, worked out by saving documents that differ in one property at a time and comparing them byte by byte, with WriteNow's own RTF export of the same document as a cross-check (experiment F1: each variant saved once). Nothing here comes from WriteNow's code or from other descriptions of the format. Certainty is stated per item; *unknown* marks bytes whose meaning is not yet clear.

All numbers are big-endian. Offsets are from the start of the data fork. WriteNow documents have file type `nX^2` and creator `nX^n`, and no resource fork.

## Container

- **Signature.** The file starts with the eight ASCII bytes `WriteNow`, followed by `00 02 00 01` (presumably a format version).
- **Blocks.** From offset 0x2a7 (in every document seen so far) the file is a chain of blocks, each starting with a 16-byte header:

  | Offset | Size | Meaning |
  |---|---|---|
  | 0 | 4 | length of the block, header included |
  | 4 | 4 | 0 for blocks that came with the new document; for blocks written later, 0x00010000 plus the block's own offset (seen in every document so far) |
  | 8 | 4 | *unknown*; differs between saves of different content (a checksum?) |
  | 12 | 2 | block type |
  | 14 | 2 | 0 |

  The last block has type 0 and fills the rest of the space in use: free space. Every small document seen so far had a data fork of exactly 4096 bytes.
- **Old copies stay.** When a part of the document changes, WriteNow writes a new block of that type and leaves the old one in the file. A small document keeps the new document's original font table (type 6) next to the current one. The current blocks are found through index blocks (type 1, see below), not by position. This, and the *Compact* check box in the "Save changes?" dialog, suggest that saving normally appends and that compacting rewrites the file without the old copies (not yet tested).
- **Header table.** Bytes 0x10 to 0xcf hold 12-byte entries of *flags* (4 bytes), *offset* (4) and *length* (4). Flags 0x40000000 and 0x60000000 mark an entry in use, 0xc0000000 an empty one. The entry at 0x10 points at the free block. The others point at the first blocks of the chain.

Block types seen so far:

| Type | Content | Certainty |
|---|---|---|
| 0 | free space | likely |
| 1 | index: entries of flags, offset, length pointing at other blocks | likely |
| 2 | text with inline formatting (below) | certain |
| 3 | index of the document's settings blocks | likely |
| 4 | colour table (below) | certain |
| 5 | style sheet: paragraph and character styles; contains the style names and ruler settings (tab positions in quarter points) | partly |
| 6 | font table (below) | certain |
| 7 | *unknown*; points at the text block | — |
| 13, 15 | document settings; type 15 contains what looks like a printer record (resolution 72 × 72, the paper rectangle) | partly |

## Text (block type 2)

The text is stored as Mac OS Roman characters, paragraphs ending in a carriage return (0x0d). Where the character formatting changes, a **format record** is inserted in the text: the byte 0xff, fourteen bytes of formatting, and the byte 0xf7. A record applies to the text after it, up to the next record. Text before the first record has the document's default format (Geneva 12, plain).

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

WriteNow's RTF export writes Condense as `\expnd-4` and Extend as `\expnd4` (one point less or more letter spacing), superscript and subscript as `\up8` and `\dn8` (4 points), dotted underline as `\uld`, double as `\uldb`, and the thick, gray, charcoal and dashed underlines as plain `\ul`.

## Tables

The font table, the colour table and the style sheet share one layout. After the block header comes the number of entries (4 bytes), 4 zero bytes, and an index with 8 bytes per entry: 4 bytes of flags (0x00 for fonts; 0x03, and 0x01 for the last entry, for colours; 0x02 for styles; meaning *unknown*), then the entry's offset, counted from the start of its own index entry. The entries follow the index, each padded to a multiple of 4 bytes.

## Font table (block type 6)

Per font an entry with the classic Mac font family number (2 bytes; Geneva 3, Times 20), four *unknown* bytes that differ per font, and the font's name as a Pascal string (a length byte, then the characters). The first font of a new document is Geneva. A font is added at the end when it is first used; format records refer to fonts by their position in this table, as the RTF export's `\f` numbers do.

## Colour table (block type 4)

Per colour an entry of 16-bit red, green and blue, 2 zero bytes, and the colour's name as a Pascal string (empty for the eight classic colours). A new document has the eight classic QuickDraw colours in this order: black, red, green, blue, cyan, magenta, yellow, white, the same eight that begin the RTF export's colour table. A colour picked from the Color palette that is not among them is added at the end; dark red from the palette was stored as (0xaaaa, 0, 0) with the name "Chili Pepper". Format records refer to colours by their position in this table.

## Open questions

- The block header's third field, block type 7, the header table's use of flags 0x40000000 versus 0x60000000.
- Whether text characters 0xf0–0xff are escaped like bytes in a format record.
- How long texts are split over several blocks, and how the index finds them in order.
- The paragraph formatting (expected in the style sheet and in records in the text), headers, footers, footnotes, tables, pictures, page breaks: experiments F2 and later.
- What *Compact* changes.
