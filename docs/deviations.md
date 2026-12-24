# Where WriteThen does something else on purpose

WriteThen copies what WriteNow 4.0.2 does, also where that is unusual. The cases below are the exceptions: WriteNow damaged the document there, or stopped working, or what it does cannot be copied here. Each names the experiment that showed it.

| WriteNow | WriteThen |
|---|---|
| Pasting a selection with a table in it into a table's cell ends WriteNow with a system error (type 33) (T11 allcell, once). | The table's cells come as paragraphs, as those of a few copied cells do in WriteNow (T5 cellcopy). |
| Table to Text, with a table within a larger selection, ends WriteNow with a system error (type 33) (T9 across, once). | Nothing happens. |
| After its table is removed, the paragraph below it has Keep on Same Page set, though nobody chose it (T6 row, once), and so have the lines Table to Text makes and the paragraph after them (T9, seven documents; T18 totext). | The paragraph stays as it was. |
| All changes made while the ruler is active are one step for Undo (R2 undotwo). | In a shell whose ruler is always active, such as the web page, each change is a step of its own; what a held spacing button does is one. |
| The keypad's Enter types nothing (K6). | It is Return, as in other applications. |
| Insert Horizontal Line… has ornaments among its fills, from the 22nd on (H2). | They are WriteNow's artwork, so the dialog has the 21 plain patterns before them. A document that has such a line keeps and shows it. |
| The arrow keys do nothing in Print Preview (V8). | They turn a row of pages, as Page Up and Page Down do; so does the scroll wheel, which the computers of WriteNow's time did not have. |
| Merging looks for the documents a letter names in WriteNow's folder and in the System Folder, and says that they have to be there. | The Mac app looks in the letter's own folder, also for a file with an extension, and then asks. A web page cannot look for files: it asks, once for each name. |
| For a text file in a merge, the question whether it has line breaks comes every time it is put in (MG2 includetext). | It comes once in a merge. |
| A text file that includes itself never ends (MG2 includeself). | A letter takes in at most 1000 documents; the next INCLUDE is an error. |
| Saved as WriteNow 2.2, a document in Geneva opens in Chicago, in WriteNow too (O1, every variant): the font's number in the file is 0. | The number is Geneva's, 3. |
| Saved as WriteNow 2.2, a tab with a leader becomes a plain tab (LD1 as22), though that format has them. | The leader stays. |
| A document without footnotes that WriteNow saved as WriteNow 2.2 has Auto-Number Footnotes off when it is opened again, whatever it was (O1, every variant but the ones with footnotes). | It is on, as in a new document, and what WriteThen saves as 2.2 says whether it is on. |
| Load… in Check Spelling opens a dictionary of WriteNow's own kind (SP1 load; what it takes was not tried). | It opens a text with a word on each line, which goes beside the English list and is kept; loading another puts that in its place, and *Remove* takes it away. |
| On paper the characters that fill a tab's room count from the edge of what the printer can print on, so they can stand elsewhere than in the window (LD2, every document). | They count from the paper's edge, and stand on paper as in the window. |
| Saved as text, a document loses its tabs that have a leader, so that "Soup……2.50" becomes "Soup2.50" (LD1 asText, asBreaks). | The text has a tab there, and so has copied text. |
| An RTF file of another program loses much that a WriteNow document can hold, and its accented letters become others (RT2): leaders, Keep on Same Page, character styles, fields, a table's row heights, merged cells and cell formats, the first page's own header. | WriteThen keeps them; what it does with each is in [import.md](../spec/import.md). |
| An RTF file with a table wider or longer than a page opens with it so, and a part of it is on no page (RT2 wide, long). | The table is as wide as the text, and parted into tables of a page at most. |
| "letter.rtf" opens as "letter.rtf (WN4)" (RT3 name). | It is "letter (WN4)", without the file's extension. |
| Opening an RTF file puts a WriteNow document beside it on the disk at once (RT3). | The document is there when it is saved, as with documents of WriteNow 2.2. |
| Saved as RTF, a table becomes loose paragraphs and leaders are lost (X1 table, LD1 asRtf). | Both are kept, and WriteThen reads back what it wrote ([export.md](../spec/export.md)). |
| It looks as the programs of its time did, and has no setting for it (D1 prefs). | Preferences… has *Appearance*: Modern, the look of today's systems, or Classic, drawn afresh in the manner of around 1990. A page is the same in both, but for what is selected: Classic inverts it, as WriteNow does. On the Mac the lines in the title bar lie behind macOS's own title and buttons, as a window has to close, tile and fill the screen like the others there. |
| The Color palette shows black as the present colour of text whose colour is not one of the palette's 88 (PC1 far, near, classic). | It shows the colour the text has, with its number as its name (`#12569a`), and marks no swatch. |
| A document opens in a window of the size and at the place on the screen it was saved with (WP1 window). | The Mac application and the browser decide that: documents were saved for screens of 512 or 640 points. What the window shows, how far it is scrolled and what is selected come back. |
| After Save, Copy Ruler, Copy Font-Size-Style, a Page Setup that is cancelled, and typing in another document, there is nothing left to undo (US1 nother, US4 savekey, copyruler, copyfss, setupmenu). | The last step can still be undone, and each document has a step of its own. |
| Undo after Copy or Cut brings back what was on the clipboard (US4 copytwo, copycut). | It does if this document copied or pasted that. What another document or program had put there does not come back: WriteThen would have to read the clipboard to know it, and macOS and browsers ask before that. |
| A document holds the characters of Mac OS Roman, those of the Macs of its time. | Others (ł, →, Cyrillic, emoji) can be typed and pasted, and are still there when the document is opened again. In its text they are question marks, which is what WriteNow shows, and a record beside it says what they are ([file-format.md](../spec/file-format.md), "The characters Mac OS Roman lacks"). A paragraph with such characters that is changed in WriteNow keeps the question marks. |
| The name of Symbol in the Font menu is in Greek letters: Σψμβολ. | It is in ordinary ones, to be read. |
| A character typed before Tab is let go is that tab's leader, however soon it comes (LD1), so that fast typing fills a tab with the next letter. | It is when Tab was down for a fifth of a second. |
