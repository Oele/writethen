# Merging

How WriteNow 4.0.2 fills in a form letter with the records of a data document: File ▸ Merge… and Merge Helper. The experiments are MG1 (the data document and the fields), MG2 (the commands), MG3 (what the letters look like, and the range), MG4 (Merge Helper, and merging to the printer) and MG6 (headers, footnotes and tables where they meet), about 170 variants. **Each variant was run once**, in a fresh boot, unless a line says otherwise; the names in parentheses are variants. Letters and data documents were written by WriteThen, opened by WriteNow and merged to a new document, which WriteNow saved.

A command or field stands in the text between « and » (⌥\ and ⇧⌥\):

    «DATA people»Dear «Name»,
    «IF City = "Paris"»See you in Paris!«ELSE»Greetings to «City».«ENDIF»

## The Merge dialog

Merge… asks for the *Range of records to merge:* All, or From … To …, and where to send the letters: New Document or Printer (Return). What the buttons do:

- **New Document** makes an untitled document with all letters, one after the other. It counts as changed: closing it asks whether to save (MG3 closing), and Revert to Saved empties it (B2, [export.md](export.md)).
- **Printer** makes the first letter in a window of its own and opens the Print dialog over it (MG4 printer). Cancel there leaves the letter in front, with no other window (printcancel).
- **From … To …** Records count from 1. Without a To the letters go on to the last record, without a From they start at the first (rfrom, rto); 0 for the first is 1 (rzero), and a To beyond the last is the last (rbeyond). With a From beyond the last record there is one empty letter (rafter). With a To before the From nothing happens (rturned). The fields do not take letters (rletters), and typing in one chooses the range instead of All.

## The data document

A WriteNow document or a text file. For a text file WriteNow asks first *Does the text file “data” have line breaks inserted?* (MG1 textfile).

- The first paragraph has the names of the fields, each paragraph after it one record (plain).
- Tabs and commas both separate fields, in one line as well (commas, mixed, commahead). Spaces around a value or a name do not count (spaces).
- Quotation marks, straight or curly, hold a value together that has commas, tabs or paragraph ends in it (quotes, quotetab, curly, quotedreturn). Two of them within such a value are one. In a value that does not start with one they are characters like others (`the "Old" one`).
- Fields that a record does not have are empty; those beyond the names are ignored (empties).
- An empty paragraph is no record (blanklines). One with only tabs is a record of empty fields (lastreturn).
- Names may have spaces, digits, hyphens and full stops (odd). Upper and lower case are the same (case). Of two fields with one name the first counts (twice). A field with a command's name cannot be reached: «Next» is the command (commandname).
- Formats in the data document are not taken over (formatted, MG3 bothformats), and neither are its footnotes: behind a value or a name they are left out, with their references (MG6 notedata, notename, each twice).

WriteNow looks for a document by the name in the letter, in its own folder and in the System Folder.

## The letter

**«DATA name»** says which document has the records. It may stand anywhere, also behind the text (later). A field before it has no value yet in the first letter and is an error there, in the others it is filled in (laterfield). A second DATA is taken out and ignored (twodata). The command itself leaves nothing behind; on a line of its own it leaves the empty line (ownline).

Commands are the same in upper and lower case (lower, MG2 lowercase), and spaces around their parts do not count (spaced, wideends).

**A field**, «Name», is replaced by the record's value.

- The value has the format of the first character behind the « (MG3 formats). A value with a paragraph end in it makes two paragraphs (MG1 quotedreturn).
- A line whose fields are all empty stays as an empty line (emptyline).
- A » that is missing: the tag ends with its paragraph, and takes the paragraph's end along (open, MG2 lines).
- A » without a « is text (stray). «Na«City»me» is a field named `Na«City`, and the rest is text (nested). Quotation marks around a name are part of it (MG2 quotename).

### IF

`«IF field operator value»…«ELSE»…«ENDIF»`; ELSE may be left out. The operators are =, <>, ≠, >, <, >=, ≥, <= and ≤.

- On the left is a field, on the right always a value that stands for itself: neither a field's name nor «Name» gives the field's value there (twofields, iffield). A value on the left is an unknown field (order).
- The value may stand between quotation marks, straight or curly, or not (texts). An empty value is `""` (blank, notequal).
- When both sides are numbers they are compared as numbers: 041, 41.0 and +41 equal 41, and 4e2 is more than 40. "1,000", "$50", "50%" and "41 years" are texts (numbers, odds).
- Texts are equal when all characters are, upper and lower case being different (texts). More and less do not work with them: it is an error, *Equal (=) and Not Equal (≠) are the only operators…*, after which the test is done as if it said = (texts).
- `«IF field»` alone holds when the field is not empty; a field with "0" or "no" is not (alone).
- There is no AND, OR or NOT: `City = "Rome" AND …` compares with the whole text, and NOT is taken as a part of the field's name (ifand, ifor, ifnot).
- IFs may stand within each other (ifnested).
- The commands leave nothing behind, but the paragraph ends around them stay: an IF that has a line of its own leaves an empty line (ifparas).

### SET and ASK

- `«SET word = value»` gives a name a value, for «word» in the text, IF and the other commands. The value is always text, never a field: `«SET Word = City»` gives "City" (setfield), and there are no sums (setsum).
- The value lasts until it is set again, also in the next letters (setkeep). A field of the data document can be given another value; the next record has its own again (setover).
- `«SET word =?»` asks *What is the value of word?* once, and the answer serves all letters (setquery). `«SET word =?Which word»` asks "Which word" (settext).
- `«ASK word =?Which word»` asks in every letter, with the answer before in the field, selected (ask). A value instead of a question is taken as with SET (askvalue).
- A question may have fields in it: `«ASK word =?Word for «Name»»` (askname). Commands in it are not carried out (asknested). A value may not: `«SET Word = «Name»»` ends at the first » (setnested, setmixed).
- The dialog has a field and the buttons Stop Merge and Continue (Return).
- A value between quotation marks may have a » in it and go on over a paragraph's end (quotedend, setparas). When the second mark is missing, everything up to the end of the text belongs to the value (openquote).

### INCLUDE

`«INCLUDE name»` puts in a document, with its formats, rulers and styles; its fields and commands are worked off after that (include, includefields). `«INCLUDE «File»»` takes the name from a field (includenested); `«INCLUDE File»` means a document called File (includename), and quotation marks are part of a name (includequoted).

A document can be put in again in the same letter and in the next ones (includekept, includekepttwice, includetext, includetexttwice). In the first runs WriteNow found a document that WriteThen had written only the first time, and said after that that it can't be found (include, includelines, includefields, includetwice): the file was marked as one that nobody had saved, and WriteNow deleted it after taking it in ([file-format.md](file-format.md), "The mark of a new document"). Without the mark it is taken every time (MG5 mended-twice and those four letters again, each once). For a text file the question about its line breaks comes every time. A text file that includes itself never ends (includeself: 60 questions, then given up).

### OMIT and NEXT

- `«OMIT»` drops the whole letter, also what stands before the command (omit, omitlate). When it is the last one, an empty page stays at the end (omitlast), and when every letter is omitted there is one empty document (onlyomit).
- `«NEXT»` goes on with the next record in the same letter (next). When there is none, the rest of the letter is left out (nextend). In a table's cell WriteNow stops responding then: with six people and five labels to a sheet the pointer was still a watch after a minute (MG6 labels, twice). Where every «NEXT» has its record such labels are right (MG6 labelsfull, twice).
- Within an IF, NEXT works only where the test holds (nextif).

## What the letters look like

- Every letter after the first starts with a page break before its first paragraph.
- Rulers, page breaks within the letter, columns and Page Setup are the letter's (rulers, pages, setup).
- A page break that the letter itself starts with does not count: the first letter has none, the others the one (breakfirst). Empty paragraphs at a letter's end stay (endempty), and so does Keep on Same Page (kept). A letter with only the DATA command makes an empty page for each record (onlydata).
- Headers, footers and footnotes come along, and their fields are filled in too (notes, oddheader), after the letter's text and with the record that is the current one at its end (partsnext). The header and footer that a document starts with are missing in the result, though those the letter has further on are there (bands). One that comes in on a later page goes on over the first page of the next letter, still with the fields of its own record (MG6 headlate, footlate, each twice).
- A footnote whose reference is in the text that IF leaves out goes with it (notedropped).
- Tables stay, and the fields in their cells are filled in where the table stands in the text: with a NEXT behind it, the cells have the record before (table, tablenext).

## When something is wrong

An alert says *Merge error:* and what it is, with Stop Merge and Continue (Return). After Continue, the command stays in the letter with ` *** Merge error:  … *** ` before its », and the merge goes on behind it.

| Message | When |
|---|---|
| Document can’t be found, is the wrong type or is already being used in the merge. | DATA or INCLUDE without a document (nofile, includenone) |
| No data in data document. | only names, or nothing at all (onlynames, nodata): there is one letter, its fields empty |
| Unrecognized field name.  It may be misspelled. | a field or an IF with an unknown name (unknown), also «» (empty) |
| An ELSE instruction isn’t matched by an IF instruction. | (elsealone) |
| An ENDIF instruction isn’t matched by an IF instruction. | (endifalone) |
| An IF instruction isn’t matched by an ENDIF instruction. | at the end of the text (ifopen): the text behind the IF is kept, whether the test holds or not, the command is gone, and the message stands at the end |
| Equal (=) and Not Equal (≠) are the only operators that can be used … | > and < with texts; it is not written in the letter |

- "Text containing header, footer, or footnote definitions cannot be inserted in views other than Document View." comes, with an OK alone, when INCLUDE in a header or a footnote names a document that has one of its own; the letter is empty then. Of a document without them the header takes the text in (MG6 headinclude, noteinclude, headplain, each twice).
- An IF with an unknown name is no IF: its ELSE and ENDIF are errors as well (ifunknown).
- Without DATA, or without its document, there is one letter with the errors in it (nocommand, nofile).
- Fields in a question with unknown names give one alert each and nothing in the question (asknested).
- **Stop Merge** in the alert leaves the letters so far and the one it stopped in, with the commands behind that place as they are (stop, stopfirst). In a question, Stop Merge and ⌘. leave an empty page instead of the letter (askstop, askcancel).

## Merge Helper

A small window at the bottom of the screen with the pop-up menus Insert Command and Insert Fieldname (⌘M).

- The first time it opens a file dialog, *Select the Data Document:*. The document chosen is put in the letter as `«DATA name»`: at the start, with the insertion point behind it (fields), or in the place of the first DATA there is (dataagain, datalater). A text file brings the question about line breaks (text). Cancel leaves the letter as it is, but the insertion point goes to its start; there are no field names then (cancel).
- When the letter names a document that is found, the helper opens without a question, with its field names, and the insertion point stays (named).
- For a document in another folder an alert says that it has to be in WriteNow's folder or in the System Folder.
- The field names are shown, and put in, in lower case: «city». A field or command replaces the selection, takes the format there, and leaves the insertion point behind it (selected, within, format). Undo Replace takes it back (undo).
- Two fields with one name are both in the menu, one without a name is not (names). A data document with only names will do (onlynames); one with nothing in it gives an empty menu, without an alert (nodata).
- While the helper is in front, the menus Format to Style are off, and so is Insert Document/Graphic… (menu). ⌘M brings it to the front when the letter covers it, and opens it again after its close box, without a question.

| Insert Command | puts in |
|---|---|
| IF | `«IF fieldname > value»text«ENDIF»` |
| IF ELSE | `«IF fieldname > value»text1«ELSE»text2«ENDIF»` |
| SET | `«SET fieldname =?»` |
| ASK | `«ASK fieldname =?message»` |
| INCLUDE | `«INCLUDE ?»` |
| OMIT, NEXT | `«OMIT»`, `«NEXT»` |
| DATA… | the file dialog again |
| «, » | the character |

## In WriteThen

The core merges (`core/src/merge.rs`), and stops where it needs a document, an answer or a decision; the shell gives it and goes on. The lab test `lab_merge` merges the letters of MG1 to MG3, and those of MG6 with notes in the data, and compares text, formats, headers, notes and page breaks with what WriteNow saved: all 137 agree. The letters with a table (table, tablenext) are not among them, because it was made in WriteNow; a unit test has what they showed. Nor are the documents that were changed in WriteNow before the merge (includesaved, and the others of MG6).

Where WriteThen differs is in [docs/deviations.md](../docs/deviations.md).

## Left out

- Whether a WriteNow document that includes itself ever ends (includeselfsaved: it was still at it, without an alert, when the variant was given up). WriteThen says after a thousand documents that it cannot find the next one.
- What Merge… ▸ Printer does with the second and later letters: the emulator has no printer, and after "Print Later" the letter was in front again (printer).
- Pictures in the data document. WriteThen leaves them out, as it does the notes.
- How long a value, a record or a name may be, and how many records there may be: WriteThen sets no limit.
- What Stop Merge does when the letters go to the printer, for the same reason as above. WriteThen prints nothing then.
