# Word documents (.docx)

WriteThen opens the documents of Word 2007 and later, and of other programs that save such files, and saves copies of its own as such. WriteNow knew nothing of this format: it is from 2006. So this is not in the spec, and WriteThen does here what serves a text that goes to somebody with Word and comes back. That is all it is for: opening and saving, and nothing of Word's besides.

The rule is that no text is lost without a word. What a WriteThen document has no place for comes as text where that makes sense. What is left out is counted, and the application says so once after opening, if somebody would miss it who has read the document in Word.

It is made from the published standard, ECMA-376, which is the same as ISO/IEC 29500, and from what is in files. No program's source was read for it. The code is in `core/src/docx_read.rs` and `core/src/docx.rs` and the folders beside them.

A document that was opened from such a file is a new one, as with RTF: the file stays as it is, and *Save* asks for a name. *Save As…* ▸ *Word (.docx)* writes a copy.

## What comes in

| In the file | In WriteThen |
|---|---|
| Fonts, sizes, bold, italic, underlines, strikethrough, colours, superscript and subscript, shadow, outline, spacing | The same. Half a point goes. Small and full capitals are typed as capitals. Hidden text shows, with a dotted underline. |
| Styles, of paragraphs and characters, on others and followed by others | Those in use and those that Word offers in its list, under the names that Word shows, with what they take from the ones they are based on |
| Alignment, indents, tabs with leaders, line spacing, space between paragraphs, keeping with the next paragraph | The same |
| Numbered lists and bullets | Each number or bullet is typed, with a tab after it, as Word had it when the file was saved |
| Tracked changes | As if all were accepted: what was put in is there, what was taken out is not, *and that is said* |
| Comments | Left out, *and their number is said* |
| Text boxes, and the text in drawings | Paragraphs, behind the one they belong to |
| Page number, date and time | They keep being up to date |
| Other fields: a table of contents, references, form fields | The text that they showed last |
| Links | Their text. An address that the text does not show is lost. |
| Footnotes | Footnotes, with their numbers or marks |
| Endnotes | Footnotes |
| Formulas | Text on one line: `(a+b)/(2)` |
| Tables, also in headers and notes | Tables: columns, heights, joined cells, lines and shades, also those that a table style gives. All lines are black, and a shade in colour stays. One that is wider than the page is as wide as the page. |
| Tables in tables and in text boxes | The paragraphs of their cells, one after the other |
| PNG, JPEG, GIF, BMP and TIFF pictures, those that the system or the browser can read, and QuickDraw's | The same, in the size and with the parts cut off that the file says. One with text around it stands in the line. |
| Windows' own drawings (EMF, WMF), charts, spreadsheets in the text | Words in their place, such as `[Picture: Our house]`, `[Chart: Sales]` and `[Object: Excel]`, *and their number is said* |
| Headers and footers, also those of left and right pages, of the first page and of sections | The same, on the pages where Word has them. A section that begins in the middle of a page has its own from the next page on, as in Word. Those of the first page of a later section have no place, *and their number is said*. |
| Sections | The first one's paper, margins and columns are the document's. A section that starts on a new page or in a new column does so. |
| Whole documents within the document (`altChunk`, `subDoc`) | Left out, *and their number is said* |
| Background colours, frames around paragraphs, watermarks | Left out. Text that could not be read without them is black. |

A document that needs a password is not opened, nor is one of Word 97 to 2003 (.doc); the message says which of the two it is and what to do (`core/src/foreign.rs`).

A damaged file is read as far as it goes, and that is said too. No part of it grows beyond what its size in the file allows, and there are limits for how deep things may lie in each other and how many there may be, so a file made to do harm does none.

*Insert Document/Graphic…* puts such a document in the text, *Import Styles…* takes its styles, and it can hold the records of a merge.

## What goes out

The file is in the form that Word itself writes. Whoever opens it can go on with it there:

- Styles are Word's styles. *Normal*, *Header*, *Footer* and *Footnote Text* are Word's own, a style by the name of *Heading 1* to *Heading 9* is Word's heading, which its outline and table of contents go by, and the others have their names. A paragraph says only what differs from its style.
- Footnotes are footnotes, and page number, date and time are fields that Word keeps up to date.
- Tables are tables, with their joined cells, lines and shades.
- A picture is a PNG file, or the JPEG that it was. Beside it is the QuickDraw picture of the document, which Word does not see and with which WriteThen opens it again as it was.
- The language of the text is there for Word's spelling: Dutch or English, whichever its small words (*het*, *van*, *the*, *that*) show most of it to be, and beside it each paragraph that is clearly in the other. Where they do not tell, the file says nothing. English is American on American paper.
- The number of a footnote is raised by Word's own superscript, for Word in a browser knows no other (it passes over `w:position`). Read back, or saved by Word, it has WriteNow's size and height again. A number that somebody gave another size or height, and other text that is raised by more or less than *Superscript* does it, says by how much; that shows in Word on a computer and in LibreOffice, and stands on the line in Word in a browser.
- The page has the margins that most of the text has, so that it needs no indents.
- A style shows Word the tab stops that all of its paragraphs have, and otherwise its paragraphs say their own. For Word in a browser gives no tab in a paragraph any width if that paragraph takes one of its style's stops away. What the style truly has stands beside it in words of WriteThen's own (`o:tabs`). Word passes these over and keeps them; if somebody has changed the style's stops there, they do not count any more. Only a style that no paragraph has can still take away a stop of the style that it is based on.
- Headers and footers are parts of sections, for Word changes them only there. A header that begins on the second page is one with a first page that is different.

Word's fonts and its way of breaking lines are its own, so a line or a page may end elsewhere there. What Word has no place for:

| In WriteThen | In Word |
|---|---|
| A picture that WriteThen itself cannot draw, of a kind that no program of today knows | An empty frame, *and the number is said* once the copy is saved. WriteThen still has it when it opens the copy. |
| Pages larger than 22 inches (56 cm), as with a strong *Reduce or enlarge* | They are 22 inches, *and that is said* |
| Rows and places of tab stops beyond 22 inches | Rows are 22 inches, and the tab stops go |
| A tab with `=` for a leader | One with dots |
| A header with a fixed height and more text than fits | The header grows |
| A header or footer that begins within a paragraph that is longer than a page | It begins a page later |
| Two styles whose names differ in capitals only, or one with the name of one of Word's own | The second gets a number |
| Grey and charcoal underlines | Grey ones; WriteThen reads them back as they were |
| What Page Setup has of WriteNow's own: Page Wrap Factor, Ruler Reduction, Fractional Widths, Auto-Number Footnotes | Nothing; read back, they are as in a new document |
| Control characters, which show nothing | They go |

## How it was tried

- Every document of the lab, 3,579 of them, written and read again comes back the same but for the table above, with the same headers on the same pages. So do 600 made-up ones, written and read twice.
- All of these files are right by the schemas of the standard. Word is strict about them, where other programs mend in silence.
- 3,445 files by other programs, of which 2,400 name Word as the program that made them and 90 LibreOffice, are read without a fault, and their text was compared with all the text in the file. Some 20 are of the form that Google Docs gives them; none were by Pages.
- LibreOffice's pages of 215 of our files were compared with ours, line for line, and what LibreOffice saves of 365 of them was read again.
- Apple's own programs were tried on 205 of our files with macOS 27. TextEdit's reader (`textutil`) has all of the text, the tables and the formats that paragraphs and letters have themselves, but knows no styles, headers or footnotes, also in files by Word and LibreOffice: so what its style says of a paragraph's font is Times there. RTF keeps its fonts and rulers in it. Quick Look, which shows a file in the Finder, follows the styles, but takes no font from the document's defaults: that is why *Normal* names it too. What TextEdit itself saves as .docx has no tables; they come as paragraphs.
- Damaged files, 20,000 of them, bring nothing down.

- Word in a browser opens letters, a long text, an article and a table of ours without a complaint, and what it saved of them came back here with what was typed there and no other difference. Word on a computer was not tried yet.
