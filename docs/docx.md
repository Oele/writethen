# Word documents (.docx)

WriteThen opens the documents of Word 2007 and later, and of other programs that save such files, and saves its own as such. WriteNow knew nothing of this format: it is from 2006. So this is not in the spec, and WriteThen does here what serves a text that goes to somebody with Word and comes back. That is all it is for: opening and saving, and nothing of Word's besides.

The rule is that no text is lost without a word. What a WriteThen document has no place for comes as text where that makes sense. What is left out is counted, and the application says so once after opening, if somebody would miss it who has read the document in Word.

It is made from the published standard, ECMA-376, which is the same as ISO/IEC 29500, and from what is in files. No program's source was read for it. The code is in `core/src/docx_read.rs` and `core/src/docx.rs` and the folders beside them.

## Whose file it is

In *Modern* a `.docx` is the document's own file, as a `.wn` is: its name is in the title, *Save* updates it, and closing, quitting and *Open Recent* go by it. *Save As…* ▸ *Word (.docx)* goes on in the new file, also with a document that was a `.wn`, which stays as it is, and with a new one. In *Classic* a document of Word opens as a new one, as with RTF, and *Save As…* ▸ *Word (.docx)* writes a copy.

*Save* asks nothing as long as nothing is lost. If something would be, it says what, before the first time that it writes over the file: *Save a Copy*, which is the answer to Return, *Replace* (*Save Anyway* in a browser that cannot write over the file and downloads a new one) and *Cancel*. After *Replace* it does not ask the same again for that document, but it does if something else would be lost. After *Save a Copy* the document goes on in the copy, and the file stays as it was. *Save As…* ▸ *Word (.docx)* asks in the same way, before the document leaves its file: about what is in the document and has no place in a `.docx`. *Save a Copy* makes the copy then, and the document stays what it was.

The copy that is kept for after a crash knows all this: such a document comes back with its `.docx`, and the question still comes.

A document stays what it was when it was opened if the look is changed: one with a `.docx` for its file is saved there in *Classic* too, with the same question, and one that *Classic* opened as a new one asks for a name in *Modern*. So a change of the look never writes over anything.

Only a file whose name ends in `.docx` and that is one is a document's own. One with macros (`.docm`) or a template (`.dotx`) opens as a new document, as do RTF, MacWrite, text and WriteNow 2.2.

### What Save keeps

What a document of Word has and WriteThen does not show, but which can be told apart and cannot go wrong, goes with its text and is written again:

- Numbers and bullets. In WriteThen they are typed text; in the file they are Word's list again, with its levels and its looks, as long as Word would show the same there. Where a number was changed or typed over, an item was added or taken out so that the numbers would differ, or a tab or an indent was changed, that paragraph is plain text in the file, with the number that it has here. So a number never comes twice, and the file holds what was seen.
- Links, with the text as it is now; not one whose text was its address and has been changed.
- Page counts, the title, the author, the numbers of captions and other fields that Word brings up to date, as long as their text is as it was.
- The form of page numbers, dates and times.
- The titles and descriptions of pictures and tables, for a screen reader.
- Tabs that go to the middle or the end of the line by themselves, as in the headers that Word offers, for as long as the paragraph has the tab stops that it had.
- Line spacing in lines, such as Word's 1.08 or 1.5, and in twentieths of a point, for as long as it is as high here.
- The file of a picture, byte for byte, unless it was turned or mirrored in the document. So a PNG picture has all of its pixels, of which a document here has at most 2000 in a row, and lets through what it let through.
- Lines that end within a paragraph, as with Shift-Return in Word. A document here has none, so each is a paragraph of its own, without room between them, and in the file they are one paragraph again. One of them that somebody gives another style, ruler or spacing is a paragraph there too.
- What is kept with the next paragraph, is all on one page or begins one, of paragraphs and of styles. *Keep on Same Page* keeps all of the text below a heading with it, where Word does so with its first lines; Word goes on doing that, unless somebody chooses *Keep on Same Page* or *Allow to Cross Page* there.
- What else a paragraph or a style says that shows nowhere here: at which level of the outline it stands, whether its first and last lines may stand alone on a page, whether its words are hyphenated and its lines numbered.
- What styles are called in the file, also where that is longer than a name can be here, and whether and where Word lists them. One that somebody renames has its new name there.
- Tables that are longer than a page, which are several here, are one again if nobody has typed between their parts. The colour, kind and width of lines come back where nobody has chosen another line; so do the height of rows that are as high as they were, rows that are repeated on each page or may go on over its end, columns that grow with their text, the room between lines and text, and the place of the text in a cell's height and the way it runs.
- How wide tables and their columns are, also a table that is wider than the text, which is as wide as that here, for as long as nobody makes a column wider or narrower; and where a table stands, also one with the text beside it, which is between two paragraphs here, for as long as nobody moves it.
- Half points in the size of letters, and room between letters; letters that stand closer to each other (kerning) or are one sign (ligatures), as Word has them in every new document; the language of each part of the text, unless it shows that it is in the other one; lines below text that a document here has not, such as a wave, for as long as the text has the line that stands for them; the font of Chinese, Japanese and Korean letters beside that of the others, and the grid that the lines of such pages stand on.
- The size of the paper, the margins, indents and tab stops to the twentieth of a point, where a document here has points and quarters of them; and how far headers and footers are from the paper's edge, which here are empty lines in them, for as long as these are there. Also the tray of the printer that the paper comes from.
- How the room beside the text is divided between the page's margins and indents, the room between default tab stops, hyphenation, whether single lines are kept together, whether changes are tracked, protection against changes, and that Word is to write no names and times into the file.
- What the file says of its fonts, by which a computer without them finds others that are like them.
- How lines are set in a document that an older Word began: whether the space below a paragraph and that above the next one add up, whether a justified line that ends with a line break is as wide as the others, and the like. It stays a document for that Word, which newer ones call *Compatibility Mode*: there justified lines can break in other places, and tables stand further to the left. Where the two add up, WriteThen shows the larger one of them, as everywhere.
- Title, author, subject, keywords, company and a document's own properties, and the label with which an office says how confidential it is.

### What it asks about

- *Of the file:* comments; tracked changes, also what was put in, which stays as text; pictures and drawings that WriteThen cannot show; text boxes and diagrams; the place beside the text, frames and effects of pictures, also that they stand askew; headers or footers without a place; documents within it; fields such as a table of contents, an index or a bibliography, and those that show nothing or go on over paragraphs; links to places in the document; formulas; endnotes; notes with letters or signs for numbers, also a single one with a mark that its writer chose, that begin again on each page or stand elsewhere; hidden text; small capitals and capitals as a format; highlighting and colour behind words; borders and colour round paragraphs, words and pages; drop caps; effects of letters, also two lines through them, a line below them in another colour than theirs, and letters spread over the line or larger than a page; page settings that differ between sections, also how far headers and footers are from the edge, line numbers, page borders and columns of different widths; text from right to left or upright; tables in tables; tables with a row that is longer than a page, which are text here; tables with lines from corner to corner, with room between their cells, with stripes in them, or with a row that is hidden or has a shade of its own; a line down the page at a tab stop; line spacing of less than single; fields to fill in, also what may be changed in a document that is protected otherwise; a digital signature; fonts within the file; what could not be read of a damaged file.
- *Of the document:* pictures that WriteThen itself cannot draw, pages larger than 22 inches, and settings that only WriteThen has: Page Wrap Factor, *Reduce or enlarge*, Ruler Reduction, footnotes that are not numbered by themselves, and leaders of tabs that Word has not: another sign than its four, two different ones to the same tab stop within a paragraph, or one to the indent of the lines below the first.
- *And anything that WriteThen does not know.* It goes through all of the file, with a list of what comes back and what nobody misses. What is on neither counts as lost.

### What goes without a word

Nobody sees these in the text, or Word makes them itself: the colours and fonts of the theme by their names, which become colours and fonts; styles that nothing uses; headers and footers with nothing in them; the style of a table, whose lines and shades each table then has itself; bookmarks that nothing leads to; numbers and bullets of pictures, which become signs; fonts for East Asian text where there is none; Word's own notes of spelling, of editing sessions, of who saved the file last and how often, and of how Word 97 to 2003 laid out a table; a page break behind which nothing comes, for which Word has no page either; the small picture for the folder; the mark that the newest versions of Word put into a file (`docMark.xml`); building blocks and data that another program put in the file; places in the text that a program marked for itself, where there is nothing to fill in or to choose; white behind letters, and letters a few hundredths wider or narrower than their font; looks of the sign at the end of a paragraph; styles for letters that change nothing about them; white letters without a dark ground, which are black, so that they can be read; tab stops beyond the edge of the paper; a second name of a style, and which style for letters belongs to one for paragraphs; that the room above and below a paragraph is as in a web page, which becomes the points that it has; the drawing that a picture was made of, or its colours before Word changed them, where the file has the picture itself too. Of a `.wn` that goes on in a `.docx`: the previous version for *Revert to Backup*, the place of the window and the selection, and the QuickDraw picture beside a PNG once Word itself has saved the file.

## What comes in

| In the file | In WriteThen |
|---|---|
| Fonts, sizes, bold, italic, underlines, strikethrough, colours, superscript and subscript, shadow, outline, spacing | The same. Half a point is not shown. Letters can be larger than the 127 points that WriteNow's menus go to, as a document of WriteNow can have them. Small and full capitals are typed as capitals. Hidden text shows, with a dotted underline. |
| Styles, of paragraphs and characters, on others and followed by others | Those in use and those that Word offers in its list, under the names that Word shows, with what they take from the ones they are based on |
| Alignment, indents, tabs with leaders, line spacing, space between paragraphs, keeping with the next paragraph | The same. All of the text below a heading stays with it. Space as in a web page is 14 points, but none between the items of a list, above the first paragraph of the text or of a cell and below the last one of a cell. |
| A line that ends within a paragraph | A paragraph, without the space that there is between paragraphs |
| A tab to a stop beyond the end of the lines, as in headers on a page with wider margins than usual | One to the end of the lines, for text at the right of the stop. In the file it stays where it was. |
| A page break at the end of a paragraph | The next paragraph begins the page. In a document that began before Word 2007 an empty line does, as there |
| Numbered lists and bullets | Each number or bullet is typed, with a tab after it, as Word had it when the file was saved |
| Tracked changes | As if all were accepted: what was put in is there, what was taken out is not, *and that is said* |
| Comments | Left out, *and their number is said* |
| Text boxes, and the text in drawings and diagrams, also in those of Office 2007 that cannot be changed | Paragraphs, behind the one they belong to |
| Page number, date and time | They keep being up to date |
| Other fields: a table of contents, references, form fields | The text that they showed last |
| Links | Their text |
| Footnotes | Footnotes, with their numbers or marks |
| Endnotes | Footnotes |
| Formulas | Text on one line: `(a+b)/(2)` |
| Tables, also in headers and notes | Tables: columns, heights, joined cells, lines and shades, also those that a table style gives. All lines are black, and a shade in colour stays. One that is wider than the text is as wide as the text. One that is longer than a page is several, each with room below it for the notes to what is in it, and a row that is longer than a page is paragraphs, except in a file that WriteThen wrote. |
| Tables in tables and in text boxes | The paragraphs of their cells, one after the other |
| PNG, JPEG, GIF, BMP and TIFF pictures, those that the system or the browser can read, and QuickDraw's | The same, in the size and with the parts cut off that the file says. One with text around it stands in the line. |
| Windows' own drawings (EMF, WMF), charts, spreadsheets in the text | Words in their place, such as `[Picture: Our house]`, `[Chart: Sales]` and `[Object: Excel]`, *and their number is said* |
| Headers and footers, also those of left and right pages, of the first page and of sections | The same, on the pages where Word has them. A letterhead that only the first page has stays there. A section that begins in the middle of a page has its own from the next page on, as in Word. Those of the first page of a later section have no place, also where that page has none and the others do, *and their number is said*. |
| Sections | The first one's paper, margins and columns are the document's. A section that starts on a new page or in a new column does so. |
| Whole documents within the document (`altChunk`, `subDoc`) | Left out, *and their number is said* |
| Background colours, frames around paragraphs, watermarks | Left out. Text that could not be read without them is black. |

A document that needs a password is not opened, nor is one of Word 97 to 2003 (.doc); the message says which of the two it is and what to do (`core/src/foreign.rs`).

A damaged file is read as far as it goes, and that is said too, also before it is saved. No part of it grows beyond what its size in the file allows, and there are limits for how deep things may lie in each other and how many there may be, so a file made to do harm does none.

*Insert Document/Graphic…* puts such a document in the text, *Import Styles…* takes its styles, and it can hold the records of a merge.

## What goes out

The file is in the form that Word itself writes. Whoever opens it can go on with it there:

- What came from a document of Word is as it was there (above).
- Styles are Word's styles. *Normal*, *Header*, *Footer* and *Footnote Text* are Word's own, a style by the name of *Heading 1* to *Heading 9* is Word's heading, which its outline and table of contents go by, and the others have their names. A paragraph says only what differs from its style.
- Footnotes are footnotes, and page number, date and time are fields that Word keeps up to date.
- Tables are tables, with their joined cells, lines and shades.
- A picture is the file that it was in the Word document or the JPEG that it is, and otherwise a PNG file. Beside that is the QuickDraw picture of the document, which Word does not see and with which WriteThen opens it again as it was.
- The language of the text is there for Word's spelling: Dutch or English, whichever its small words (*het*, *van*, *the*, *that*) show most of it to be, and beside it each paragraph that is clearly in the other. Where they do not tell, the file says nothing. English is American on American paper.
- The number of a footnote is raised by Word's own superscript, for Word in a browser knows no other (it passes over `w:position`). Read back, or saved by Word, it has WriteNow's size and height again. A number that somebody gave another size or height, and other text that is raised by more or less than *Superscript* does it, says by how much; that shows in Word on a computer and in LibreOffice, and stands on the line in Word in a browser.
- The page has the margins that most of the text has, so that it needs no indents.
- A style shows Word the tab stops that all of its paragraphs have, and otherwise its paragraphs say their own. For Word in a browser gives no tab in a paragraph any width if that paragraph takes one of its style's stops away. What the style truly has stands beside it in words of WriteThen's own (`o:tabs`). Word passes these over and keeps them; if somebody has changed the style's stops there, they do not count any more. Only a style that no paragraph has can still take away a stop of the style that it is based on.
- Headers and footers are parts of sections, for Word changes them only there. A header that begins on the second page is one with a first page that is different.

Word's fonts and its way of breaking lines are its own, so a line or a page may end elsewhere there. What Word has no place for is this. Where a document goes on in the file, *Save* asks about it first; where it only writes a copy, as in *Classic*, WriteThen says once it is saved what the pages and the pictures of the copy are like.

| In WriteThen | In Word |
|---|---|
| A picture that WriteThen itself cannot draw, of a kind that no program of today knows | An empty frame, *and that is asked about*. WriteThen still has it when it opens the file. |
| Pages larger than 22 inches (56 cm), as with a strong *Reduce or enlarge* | They are 22 inches, *and that is asked about* |
| Rows and places of tab stops beyond 22 inches | Rows are 22 inches, and the tab stops go |
| A tab with another leader than `.`, `-`, `_` and `·`, for instance `=` | One with dots, or with the sign of those that is like it, *and that is asked about* |
| Tabs of one paragraph that go to the same stop, one with a leader and one without, or with another | They have the same one, *and that is asked about* |
| A tab with a leader that goes to the indent of the lines below the first | One without, *and that is asked about* |
| A table that is to stay on the page of the text before it | It may begin on the next one |
| A header with a fixed height and more text than fits | The header grows |
| A header or footer that begins within a paragraph that is longer than a page | It begins a page later |
| Two styles whose names differ in capitals only, or one with the name of one of Word's own | The second gets a number |
| Grey and charcoal underlines | Grey ones; WriteThen reads them back as they were |
| What Page Setup has of WriteNow's own: Page Wrap Factor, Ruler Reduction, Auto-Number Footnotes | Nothing, *and that is asked about*; read back, they are as in a new document |
| Control characters, which show nothing | They go |

## How it was tried

- Every document of the lab, 3,579 of them, written and read again comes back the same but for the table above, with the same headers on the same pages. So do 600 made-up ones, written and read twice.
- All of these files are right by the schemas of the standard. Word is strict about them, where other programs mend in silence. The tests read each part of each file that they write as strictly (`core/src/docx/strict.rs`), as WriteThen's own reader takes what it can get.
- 3,445 files by other programs, of which 2,400 name Word as the program that made them and 90 LibreOffice, are read without a fault, and their text was compared with all the text in the file. Some 20 are of the form that Google Docs gives them; none were by Pages.
- LibreOffice's pages of 215 of our files were compared with ours, line for line, and what LibreOffice saves of 365 of them was read again.
- Apple's own programs were tried on 205 of our files with macOS 27. TextEdit's reader (`textutil`) has all of the text, the tables and the formats that paragraphs and letters have themselves, but knows no styles, headers or footnotes, also in files by Word and LibreOffice: so what its style says of a paragraph's font is Times there. RTF keeps its fonts and rulers in it. Quick Look, which shows a file in the Finder, follows the styles, but takes no font from the document's defaults: that is why *Normal* names it too. What TextEdit itself saves as .docx has no tables; they come as paragraphs.
- Damaged files, 20,000 of them, bring nothing down. Nor do 77,520 copies of 324 documents that people made with Word, with things gone, twice or elsewhere in them, or with numbers that no paper, table or list has (`core/src/docx_read/tests/damage.rs`): 77,479 were read, and each of those was edited, printed and saved in every format. 646 others got 60 random edits each.
- Save on a document of Word: 3,381 files by other programs were opened and saved in their place, and opened again. Lists, links, fields and descriptions all came back. Of 1,652 it can keep everything. About the others it asks: most of these files were made to try out one rare thing of Word each. LibreOffice shows the same text in 286 of 304 of those with nothing to lose, before and after, and the same number of pages in 302 of 305. What is different there is fields with the time or with who saved a file and how often, damaged files, numbers in Chinese signs of double width, and a page break at the very end, which had an empty page behind it here until Word itself showed that there is none.
- Save after edits: 3,381 of those files were edited at random (`core/src/docx_read/tests/monkey.rs`), 169,408 steps in all, saved in their place 20,505 times on the way, opened again each time and compared, also by way of the copy for after a crash. Six of them had something else at the end: a header that somebody put into the middle of a narrow cell begins at the start of the cell, a header with nothing in it has less room, and after a crash a sign of Symbol or a ruler is rounded. More than 100,000 such saves before that had shown what was wrong. 1,692 of the edited files are right by the schemas. LibreOffice shows all of the text in the 148 that it was given.
- Of 60 letters, forms and reports that a government offers for download it can keep everything of 8. It asks about what one sees there: an address or a letterhead in a text box (35 of them), pictures that WriteThen cannot show (18), fields to fill in (13), highlighting (11), sections with other margins or another paper (11), a table of contents (10). A letter or a report that somebody typed, with headings, lists, tables, notes and pictures in the text, has none of these.
- 354 letters, reports, forms and lists of questions, those 60 among them, that people in offices of three governments made with Word from about 2006 to 2026, in English and in Dutch. All open but one, which is damaged. Each word in them was counted in the file and in the text here, and none is missing without a question. Of 103 WriteThen can keep everything. About the others it asks: text boxes (125 of them), pictures that WriteThen cannot show (79), borders and colours behind text (78), fields (57), other pages in some sections (53). Then a word, a cell and a paragraph were changed, and nothing else in the file was. What is saved is right by the schemas, and does not grow when it is saved again. LibreOffice gives 102 of those 103 as many pages as before; the last one has a font that LibreOffice did not have, and it took two others for it. 876 damaged copies of some 70 of them bring nothing down.
- 324 of those were edited at random as well, 2,400 times in a round: with every command there is, saved in their place, opened again each time and compared, also by way of the copy for after a crash. The first such round had something else at the end 411 times. It and those after it showed more than twenty faults, which are mended. The last one, of 143,489 steps and 16,546 saves, had four, and all text was there in each: a row of a table 10 points higher, beneath a logo wider than its cell, which is mended too, one 3 points higher, a tab stop beyond the end of a footer's lines that was gone, and a header that somebody had put into the middle of a table and that began at the table's start. Every change to WriteThen is tried this way with other edits.
- 3,858 documents of WriteThen were saved as .docx, opened again and compared line for line with what they were. 163 are asked about, and 14 look different without a question, all by the table above or by less than a point.
- Word in a browser opens letters, a long text, an article and a table of ours without a complaint, and what it saved of them came back here with what was typed there and no other difference. It also opens eleven of ours after 80 random edits each. Three made-up letters for Word 2007, 2010 and 2013, with what goes back to Word unseen, look the same there before and after they were saved here: each line begins at the same place. Word on a computer was not tried yet.
