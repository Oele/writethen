# Features

What a user of WriteNow would look for, and whether WriteThen has it: one row for a command, a dialog, a tool or a behaviour, or for a few that belong together and stand alike. The list is there to be counted: `docs/count-features` (with `--nl` in Dutch) prints how much is done on each platform and what is still missing. What WriteNow does in each case is in [`spec/`](../spec/); what WriteThen does differently on purpose is in [deviations.md](deviations.md).

A status says what the code of that platform does today, not what is planned. The core may be ahead of it: a feature counts only when the application or the page gives the user a way to use it. The statuses come from reading the code; a `yes` is no proof that somebody has tried it.

- `yes`: it is there, connected to the core, and does what WriteNow does. It may look different.
- `part`: it can be used, but something is missing; the note says what.
- `no`: it is not there; the note says what is missing.
- `-`: it does not apply on that platform, for the reason in the note. It is not counted.

The applications for Linux and Windows are the web page in windows of their own, so they have what the Web column has, and more because a program may do what a page may not: documents open from the desktop, each in a window; Save writes into the file without the browser's question; the merge finds the data document beside the letter; Paste in the menu keeps the formats of other programs too; the computer's fonts are there without a question; and they never need a network. GNOME and its relatives, and Windows, ask before they log out while something is not saved (Xfce does not). As a Flatpak the one for Linux sees only the files that the user chooses, opens or drops: it asks for the data document of a merge, and a file dropped from a file manager that knows nothing of Flatpaks has to be opened with Open….

Safari has no column of its own: the Web column holds there too, as tried in Safari 27.2 (every change on macOS 15, twice on macOS 26), but for the keys that it keeps for itself (see the notes). Save puts a copy into the Downloads folder without a question. On Apple's processors Safari's own engine can crash, as it did soon after the opening in one of 1,112 pages; Safari then loads the page anew, and what was not saved comes back. On an iPhone and an iPad (iOS 27.2, in the simulator) the page works by finger and with the keyboard on the screen.

A `yes` counts as one and a `part` as a half in the percentage. Whoever changes a feature changes its row in the same commit. Every table has the same six columns, and every `part`, `no` and `-` has a note; a note about one platform starts with its name.

## File

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| New | yes | yes | yes | yes | |
| Open… | yes | yes | yes | yes | |
| Several documents open at once, with a list of them | yes | yes | yes | part | Mac: the list is in the Window menu. Web: one document in a browser tab; New and Open… replace it. |
| Insert Document/Graphic… with a document of WriteNow, MacWrite or Word, an RTF or a text file | yes | yes | yes | yes | |
| Close, with a question to save the changes first | yes | yes | yes | yes | Modern says what is lost otherwise. Mac: in macOS's words. Web: New and Open… ask it; when the tab is closed the browser asks in its own words. |
| The document's name says whether there are changes that are not saved (Modern) | yes | yes | yes | yes | A dot in the title of the window or the tab. Web: also *Edited* behind the name, which stands in the menu bar there. Mac: the system's dot in the close button. |
| Save | yes | yes | yes | part | A document that was opened out of a letter in a mail program gets a place among the user's own first, with the dialog of Save As…. Web: Chrome and Edge write in the document's own file, and ask the user before the first time if it was opened. Other browsers cannot, nor can those two in a frame of another site or where a setting forbids it: there every save downloads a copy. |
| Save As… | yes | yes | yes | yes | Modern calls WriteNow 4's kind of file WriteThen, goes on in a document of Word too, and has MacWrite and WriteNow 2.2 last, as older kinds. |
| Revert to Saved | yes | yes | yes | yes | Undo takes it back, as in WriteNow. In Modern it is dimmed while the document was never saved. |
| Revert to Backup | yes | yes | yes | yes | To the document as it was saved the time before. WriteThen keeps that while the document is open, not in the file. |
| Merge… | yes | yes | yes | part | Linux: as a Flatpak it asks for the data document. Web: a page cannot look for that, so it asks for each document that the letter names; the letters take the letter's place, as the page has one document. |
| Merge Helper | yes | yes | yes | yes | |
| Save As Default Document | yes | yes | yes | yes | With a button to go back to WriteThen's own, which WriteNow lacks. Modern says what a default document is, and Return does not make one. |
| WriteNow Preferences… | part | part | part | part | It has the language, the quotation marks, the ruler's unit, which is the region's until one chooses, the pointer, what happens to changes by hand, the fonts in the Font menu, and Look & Feel. The others have rows under their subjects, or are for an old Mac. |
| Opening a document from the desktop | yes | yes | yes | part | Mac: from the Finder. Web: when it is installed as an application, in Chrome or Edge. |
| Working without a network | yes | yes | yes | yes | Web: after the first visit. |
| Bringing back what was not saved, after a crash, a power cut or a kill | yes | yes | yes | yes | WriteNow lacks it. A document with changes that are not saved has a copy, made a few seconds after a change and every half minute at the latest; it goes when the document is saved, closed without saving, or again as it was saved. The next start opens each copy as a changed document with its name, and says so in a sentence. On the web page and on Linux it is the same when only the core stops, by a fault: the page then asks it nothing more, and the copy opens in a new page or window. The copies stay on the computer: Mac: in `Application Support/WriteThen/Unsaved` in the user's Library, which backups pass over; Linux: in `~/.local/state/writethen/unsaved`; Windows: in `%LOCALAPPDATA%\WriteThen\unsaved`, or in `%USERPROFILE%\.writethen\unsaved` once WriteThen was there from Microsoft's Store ([store.md](store.md)); all three for the user alone; Web: in the browser's storage for the page (IndexedDB), of which a private window may have none. Mac and Linux: Save goes to the document's old file if nobody has changed that since, else it asks for a name. Web: so it does in Chrome and Edge, after their question; if somebody has changed the file, it asks whether to replace that. |
| About | yes | yes | yes | yes | Web: in the File menu, with the day and the commit it was made from. |
| A guide to the program, in the Help menu | yes | yes | yes | yes | WriteThen's own (`docs/guide`), with every command and key. It is part of each program and needs no network. |

## Edit

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Undo and Redo, with the name of the step | yes | yes | yes | yes | In Modern step by step, at least a thousand. In Classic one step, as in WriteNow; Copy is one too, and Undo then gives back what was on the clipboard. |
| Cut, Copy and Paste | yes | yes | yes | yes | |
| Copying with formats to another WriteThen document | yes | yes | yes | yes | Web: between its tabs in one browser. |
| Copying with formats to other programs | yes | yes | yes | part | Web: RTF, as far as the browser passes it on. Safari does not, and Firefox spoils it: other programs get the text alone from there. |
| Pasting text from other programs, with its formats | yes | yes | yes | part | Web: with ⌘V, as far as the browser passes RTF on, which Safari does not; Paste in the menu gets the text alone. |
| Clear and Select All | yes | yes | yes | yes | |
| Show Clipboard | yes | yes | yes | yes | It stays in front of the document. Web: what another program copied shows when the browser lets the page look. |
| Count… and Count Selection… | yes | yes | yes | yes | |
| Change Case… | yes | yes | yes | yes | |
| A menu at the pointer for what is under it (Modern) | yes | yes | yes | yes | By the right mouse button, or Control and a click. WriteNow has none, and Classic neither. With guesses for a wrong word, the tools for the cells in a table, a picture's own size, and a way to open a header, footer or footnote. On the page the menu key and Shift+F10 open it too. |

## Format

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Page Break and Column Break | yes | yes | yes | yes | |
| Keep on Same Page and Allow to Cross Page | yes | yes | yes | yes | |
| Insert Page # | yes | yes | yes | yes | |
| Insert Date/Time…, fixed or updating | yes | yes | yes | yes | In Modern in the forms of the user's language and region too, as text. |
| Insert Soft Hyphen | yes | yes | yes | yes | |

## Custom

The commands for styles are under Styles.

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Copy Ruler and Paste Ruler | yes | yes | yes | yes | |
| Copy and Paste Font-Size-Style | yes | yes | yes | yes | |

## Font, Size and Style

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Font menu with the fonts of WriteNow's time | yes | yes | yes | yes | |
| The computer's other fonts in the Font menu | yes | yes | yes | part | However many there are, the menu opens at once, and a name gets the letters of its font when it is in sight; on the Mac all of them have been looked at in the first seconds after the start. That of one with signs for letters is in the menu's own. Web: in Chrome and Edge on a computer, once the user allows it. Other browsers do not tell a page which fonts there are. |
| The classic fonts themselves | part | part | part | part | The computer's own stand in for those it lacks, so lines can break elsewhere than in WriteNow: about one in four. |
| Sizes from 9 to 72 point, and Other… | yes | yes | yes | yes | |
| Smaller and Larger | yes | yes | yes | yes | |
| Plain Text, Bold and Italic | yes | yes | yes | yes | |
| Underline in seven kinds | yes | yes | yes | yes | |
| Outline and Shadow | yes | yes | yes | yes | |
| Condense and Extend | yes | yes | yes | yes | |
| Strike Thru | yes | yes | yes | yes | |
| Color, with WriteNow's 88 colours | yes | yes | yes | yes | |
| The current colour and its name in the palette | yes | yes | yes | yes | The names are WriteThen's own. |
| Superscript, Subscript and None in the menu | yes | yes | yes | yes | |
| Raising and lowering by a point with ⌘H and ⌘L (Classic) | yes | yes | yes | part | In Modern the keys do what the menu does, and ⌘. is Superscript, unless it has something to cancel. Web: Safari keeps ⌘H and ⌘L. |
| Check marks for the selected text's format | yes | yes | yes | yes | |
| Fonts and styles in the menus shown as they look | yes | yes | yes | yes | A preference shows the fonts' names in the menu's own letters. |

## View

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Document View, with pages as on paper | yes | yes | yes | yes | In Modern the command is called *Back to the Text* in the two other views, where a button and Escape do it too. |
| Header/Footer View and Footnote View | yes | yes | yes | yes | |
| Bring Ruler to Front | - | - | - | - | The ruler always shows and always works. |
| Show Markers | yes | yes | yes | yes | |
| Show Invisibles | yes | yes | yes | yes | |
| Hide Graphics | yes | yes | yes | yes | |
| Go to Page… and Go to Selection | yes | yes | yes | yes | |
| Scrolling along with the typing | yes | yes | yes | yes | In Classic from a third of the window down, as WriteNow; in Modern where the line would leave the window. |
| Zoom: 50 to 400 % and Fit Width, by a pop-up, commands, keys, the wheel with Control (⌘) and two fingers on a trackpad | yes | yes | yes | yes | WriteNow has none. On a touch screen by the pop-up at the top right, in Safari also with two fingers. In Modern by ⌘+, ⌘- and ⌘0, in Classic by keys that WriteNow does not have. |
| Clean Up Windows… | yes | part | yes | - | Mac: in the Window menu. Linux: under X11; under Wayland no program may place its windows, and the command is dimmed. Web: a page has one document. |
| Send Window Behind | yes | part | yes | - | Mac: in the Window menu. Linux: under X11; under Wayland no program may do it, and the command is dimmed. Web: a page has one document. |
| Save Window Locations (a preference) | yes | part | yes | - | Mac and Windows: always, for the last hundred files. Linux: the same under X11; under Wayland a file's window is as large as it was, but where it opens is the desktop's choice. Web: the browser has the windows. |

## Typing and selecting

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Typing, with quotation marks made curly | yes | yes | yes | yes | |
| Straight quotation marks (a preference) | yes | yes | yes | yes | |
| Accented letters with dead keys | yes | yes | yes | yes | Mac: also from the list that a held key shows, and what dictation puts right takes the place of the words it was. |
| Tab leaders, such as dots: a character typed before Tab is let go | yes | yes | yes | yes | |
| WriteNow's ⌘ keys for the menus' commands | yes | yes | yes | part | Web: browsers keep the keys of New, Plain Text, Insert New Footnote, Insert Table and Change Case. Safari leaves the page the last two, but keeps those of Open…, Merge Helper, Superscript, Subscript and the four that copy and paste a ruler or a font, size and style. The menus there do not show such a key; the page in a window of its own, once installed, has them all but New's. |
| The keys that these commands have in most programs now (Modern) | yes | yes | yes | yes | ⇧⌘Z and ⌘Y are Redo, ⇧⌘S Save As…, ⌘Return a page break and F7 Check Spelling. On a Mac ⌘H is Hide and ⌘M Minimize, elsewhere Ctrl+H is Find/Replace. WriteNow's commands with such a key have another or none. A style that has ⇧⌘S or F7 keeps it. |
| Arrow keys, also by word and to the edges | yes | yes | yes | yes | |
| The system's own keys for text (Modern) | yes | yes | yes | yes | By word and paragraph, to the ends of the document, deleting a word or up to the line's start. On the page as on the computer it is seen on: the keys of macOS there, else those of Windows and Linux, where Home, End, Page Up and Page Down take the insertion point along. In the Mac application AppKit says what a key does, so that key bindings of one's own work too: also ⌃A, ⌃E, ⌃K and the others with Control, but not ⌃T and ⌃Y. |
| Home, End, Page Up and Page Down scroll | yes | yes | yes | yes | Linux, Windows and the page there: in Classic. |
| Selecting with Shift and the movement keys | yes | yes | yes | yes | |
| A click places the insertion point | yes | yes | yes | yes | |
| Double click for a word, triple for a paragraph | yes | yes | yes | yes | |
| Selecting with a drag or a Shift-click | yes | yes | yes | yes | |
| Deleting backward and forward | yes | yes | yes | yes | |
| Spaces round cut and pasted words put right | yes | yes | yes | yes | |

## Ruler

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| A scale in inches with the margins and tabs | yes | yes | yes | yes | |
| Centimetres on the ruler (a preference) | yes | yes | yes | yes | |
| Ruler Reduction (in Page Setup), for the ruler and the lengths in the dialog | yes | yes | yes | yes | |
| Alignment left, centred, right and justified | yes | yes | yes | yes | Also ⇧⌘L, ⇧⌘C, ⇧⌘R and ⇧⌘J. |
| Left and right margins and first-line indent | yes | yes | yes | yes | In Modern their marks have names beside them. |
| Left, centre, right and decimal tabs | yes | yes | yes | yes | A decimal tab takes a decimal comma as well: 4,50. |
| Snapping to sixteenths of an inch, free with Option | yes | yes | yes | yes | |
| Shift and ⌘ for several paragraphs with rulers of their own | yes | yes | yes | yes | |
| Line spacing in points, fixed or flexible | yes | yes | yes | yes | |
| Buttons for a point more or less line spacing | yes | yes | yes | yes | |
| Shift and ⌘ for the line spacing | yes | yes | yes | yes | |
| Space above and below paragraphs, and none between those of one style | yes | yes | yes | yes | WriteNow has none. In Modern by *Space Between Paragraphs…* in the Format menu, also for a paragraph style; Classic shows it. RTF files have it too. That there is none between those of one style comes with a file, and stays; there is no command for it. |

## Tables

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Insert Table, in eight formats | yes | yes | yes | yes | |
| A column's width, by dragging the line beside it (Modern) | yes | yes | yes | yes | WriteNow has none, and Classic neither. By the mouse only. |
| Text to Table and Table to Text | yes | yes | yes | yes | |
| A table's own margins and alignment, which stay when those of the text around it change | yes | yes | yes | yes | |
| Typing in cells, with rows that grow | yes | yes | yes | yes | |
| Tab and ⇧Tab between cells, a new row after the last | yes | yes | yes | yes | |
| Choosing several cells, and commands on all of them | yes | yes | yes | yes | |
| Adding and removing columns and rows | yes | yes | yes | yes | |
| Cutting cells in two and joining them | yes | yes | yes | yes | |
| A colour behind the cells | yes | yes | yes | yes | |
| Borders, in six line styles | yes | yes | yes | yes | A pop-up menu for each edge instead of a picture to click. In Modern with a picture of the cells as they will be, and one for all round. |

## Pictures and lines

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Inserting a QuickDraw picture (PICT) | yes | yes | yes | yes | |
| Inserting a picture of today (PNG, JPEG and others) | yes | yes | yes | yes | One that is wider than the text of a new document, or higher than a page, is made smaller. |
| Everything in a QuickDraw picture drawn | part | part | part | part | Its text too, in today's fonts, and QuickTime's JPEG images. For other QuickTime images the words show that the picture has in their stead. |
| Dragging a picture from another program to its place in the text | yes | yes | yes | yes | The place shows meanwhile. A document that is dragged onto the window opens. Mac: onto the text and the desk round it, not onto the ruler; a picture that a program only promises to make a file of, as Photos does, is not taken yet. |
| Pasting a picture from another program | yes | yes | yes | yes | |
| Copying a picture to another program | yes | yes | yes | part | A picture copied alone is a PNG file too, as sharp as it is; among text it is in the RTF, as PNG and as a QuickDraw picture, and on the Mac in RTFD, which TextEdit takes. Web: among text as far as the browser passes RTF on. |
| Choosing a picture and scaling it by its corner | yes | yes | yes | yes | |
| Cropping a picture, and moving it within its frame | yes | yes | yes | yes | |
| Insert Horizontal Line… | yes | yes | yes | yes | Without the ornaments among the fills, which are WriteNow's artwork. |

## Headers, footers and footnotes

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Insert New Header and Insert New Footer | yes | yes | yes | yes | |
| Insert New Footnote | yes | yes | yes | yes | |
| Headers and footers for even or odd pages | yes | yes | yes | yes | |
| Heights that follow the text or are set in Page Setup | yes | yes | yes | yes | |
| Numbering of footnotes, with a starting number, or none | yes | yes | yes | yes | |
| Long footnotes that go on on the next page | yes | yes | yes | yes | |
| A double click on the page opens the header, footer or note it hits | yes | yes | yes | yes | |
| A question before a marker is deleted | yes | yes | yes | yes | In Modern it says what goes with the text, and Return does not delete it. |
| Tables in headers, footers and notes | yes | yes | yes | yes | |
| Changing the look of several headers, footers or notes at once | yes | yes | yes | yes | ⌘A, a drag or a Shift-click selects them. |

## Styles

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Choosing a paragraph or character style | yes | yes | yes | yes | |
| New paragraph and character styles | yes | yes | yes | yes | |
| Defining a style with the menus and the ruler | yes | yes | yes | yes | |
| Affects boxes and the definition in words | yes | yes | yes | yes | |
| Opaque and Transparent character styles | yes | yes | yes | yes | |
| Styles based on another, and one for the next paragraph | yes | yes | yes | yes | |
| A key for a style | yes | yes | yes | yes | Web: the browser keeps some of ⌘5 to ⌘9 for itself, Safari all of them, and every function key no style has. |
| Edit/Delete Style…, also to give a style another name or base | yes | yes | yes | yes | |
| Add to Style, and Remove what was changed by hand | yes | yes | yes | yes | |
| Import Styles… | yes | yes | yes | yes | |
| The current styles at the bottom of the window | yes | yes | yes | yes | In Modern with a name above each. |
| Dropping changes by hand when a style is edited (a preference) | yes | yes | yes | yes | |

## Find/Replace

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Find and Find Again | yes | yes | yes | yes | |
| Find Backward and Wrap Around | yes | yes | yes | yes | In Modern Find goes round the whole document by itself, and there is no box for it. |
| Whole Word and Match Case | yes | yes | yes | yes | |
| Replace, and Replace, then Find | yes | yes | yes | yes | |
| Replace All, with how many were replaced | yes | yes | yes | yes | |
| Searching in tables, notes and headers | yes | yes | yes | yes | |
| Finding returns and tabs, and putting them in (`^R`, `^T`) | yes | yes | yes | yes | |

## Spelling

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Check, through tables, notes and headers too | yes | yes | yes | yes | With free lists of words, not WriteNow's dictionary. In Modern it begins with the command, and Return goes on until something is done in the text. |
| Guesses to click, and Check after replace | yes | yes | yes | yes | |
| Ignore | yes | yes | yes | yes | |
| Learn and Forget, also for the next documents | yes | yes | yes | yes | |
| The language to check in: English or Dutch | yes | yes | yes | yes | Each paragraph in the one that it is in, or all in the one chosen in the window. WriteNow had a dictionary for English only. |
| Load… another dictionary | part | part | part | part | A text with a word on each line, beside the list of either language and kept for the next time. Not the dictionaries made for WriteNow. |

## Printing and preview

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Print… | yes | yes | yes | yes | iPhone and iPad: a page is printed a little smaller, because iOS keeps the edges of the paper white. A4 pages on US Letter paper have an empty sheet after each; choose A4 there. |
| Print in the printer's full sharpness | yes | yes | yes | yes | Linux and web: but for a page with a picture that inverts what is under it, as some old QuickDraw pictures do. That one goes to the printer as a picture of 288 dots to the inch. |
| Odd or even pages only, and reverse order | yes | yes | yes | part | Windows: on a tab of WriteThen's own in the dialog. The new print window of Windows 11 does not show that; there *Custom range* takes pages such as 1,3,5, and nothing reverses them. Web: as far as the browser's dialog has them. |
| Page Setup: paper, landscape, reduce or enlarge | yes | yes | yes | yes | A new document has the paper of the region: A4, or US Letter in North America and where else it is used. |
| Page Setup: number of columns | yes | yes | yes | yes | |
| Page Setup: starting page number | yes | yes | yes | yes | |
| Page Setup: binding margins, alternating | yes | yes | yes | yes | |
| Page Setup: page wrap factor | yes | yes | yes | yes | |
| Page Setup: fractional widths | yes | yes | yes | yes | Off, as in a new document, the letters of the old Macs' eight text fonts stand a little further apart or closer together, and bold ones are a little wider, so that lines end near where they do in WriteNow; on, they are as wide as the font has them. |
| Print Preview, with Print and Done | yes | yes | yes | yes | Mac: a window of its own, which follows what is typed in the document meanwhile. |
| Preview: one page or two | yes | yes | yes | yes | |
| Preview: many pages | yes | yes | yes | yes | |
| Preview: page numbers under many pages | yes | yes | yes | yes | |
| Preview: Facing, spreads with the first page alone on the right | yes | yes | yes | yes | |
| Preview: opening at the insertion point's page, in the view it was left with | yes | yes | yes | yes | |
| Preview: scrolling to other pages, a row at a time | yes | yes | yes | yes | |
| Preview: the magnifier shows a page at full size, at the place clicked | yes | yes | yes | yes | |
| Preview: the hand | yes | yes | yes | yes | |
| Preview: the third tool, going to the page clicked in the document | yes | yes | yes | yes | |

## File formats

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Opening WriteNow 4 documents | yes | yes | yes | yes | |
| Saving WriteNow 4 documents | yes | yes | yes | yes | |
| A document opens where it was when it was saved: the place, the selection, the view | yes | yes | yes | yes | The window's size and its place on the screen are not taken from the file. |
| Characters that WriteNow has not (ł, →, Greek, emoji), kept in a saved document | yes | yes | yes | yes | WriteNow shows a question mark for each. What a reader sees as one character though it is several for Unicode, such as a flag, a family or a letter with an accent of its own, is one for the insertion point, Find and Count…, and takes the room it is drawn in; in WriteNow it is several question marks. |
| Opening text files, with or without line breaks | yes | yes | yes | yes | Modern asks only where the lines do not tell whether they were broken by hand. |
| Opening documents of WriteNow 1 to 3 | yes | yes | yes | yes | |
| Opening MacWrite documents | yes | yes | yes | yes | Those of the versions before MacWrite II. |
| Opening documents of Word (.docx) | yes | yes | yes | yes | WriteNow has none. In Modern the file is the document's own, and Save updates it; if something would be lost, it asks first. In Classic a new document. What comes in, and what is left out and said, is in [docx.md](docx.md). |
| Opening other word processors' documents | part | part | part | part | MacWrite, Word, and RTF, which most others can save. Not MacWrite II, Works, WordPerfect and Word from before 2007 (.doc). Of an old document of Word, one of Pages or LibreOffice, a PDF and a picture it says what the file is and how to get it here all the same. |
| Saving as text, with or without line breaks | yes | yes | yes | yes | |
| Saving as RTF | yes | yes | yes | yes | |
| Saving for Word (.docx) | yes | yes | yes | yes | WriteNow has none. In Modern the document goes on in that file, in Classic it is a copy. [docx.md](docx.md) says what Word has no place for. |
| Saving as MacWrite | yes | yes | yes | yes | A copy, for MacWrite holds less: [macwrite.md](../spec/macwrite.md) has a table. |
| Saving as Microsoft Works | no | no | no | no | The type is not in Save As… |
| Saving as WriteNow 2.2 | yes | yes | yes | yes | |

## Accessibility

WriteNow has none of this but the keys of its commands.

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| The text, the selection and the place for a screen reader | yes | yes | yes | yes | With how letters look after a command that changes it. Tried with VoiceOver, Orca and NVDA, by the words that they speak; of the page in a browser only what a screen reader asks for was looked at. Reading aloud goes on over the pages on the Mac and Windows; on Linux and the web it ends with the page. |
| Menus without a mouse | yes | yes | yes | yes | Mac: macOS's own. The others: F10 and the arrows; on Windows also Alt. |
| The ruler without a mouse | yes | yes | yes | yes | F6, Tab and the arrows; on the Mac also ⌃Tab. |
| Dialogs, panels and buttons with names and states for a screen reader | yes | yes | yes | yes | |
| Text in the window that stands out enough (4.5 to 1) in both looks | yes | yes | yes | yes | Mac: also in dark mode. Its button for Return has the colour that is chosen in macOS. |
| An insertion point that does not blink, for whoever asks for less motion | yes | yes | yes | yes | |

## Language

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| Menus, dialogs, messages and what a screen reader hears in the computer's language: English or Dutch | yes | yes | yes | yes | Mac: what macOS adds to the menus and its panels to open, save and print are in macOS's own language. Linux, Windows: the system's part of a dialog is Dutch if the system has that. |
| The language chosen in Preferences, at once and for the next time | yes | yes | yes | yes | Mac, Linux, Windows: the system's own dialogs follow at the next start. |
| Dates and times inserted in that language, and decimal commas in it | yes | yes | yes | yes | |
| The guide in Dutch | yes | yes | yes | yes | All twenty pages, with pictures of the Dutch program. |

## Look & Feel

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| The choice between Modern and Classic, in Preferences | yes | yes | yes | yes | Mac: the menus, the panels to open, save and print, and a window's title, buttons and corners are macOS's in both. |
| The same choice at the top right of the window, beside how large the pages show with the sizes to choose | yes | yes | yes | yes | In the menu bar, and as the menus without a mouse. Mac: in the title bar, as the last part of the window for F6. |
| A window at the first start with a picture of both, to choose one | yes | yes | yes | yes | Once, for whoever has never chosen, after the document is there and in one window. |
| Grey round the pages, also above the first and below the last (Modern) | yes | yes | yes | yes | |
| Classic's window, dragged by its title, sized at its corner and zoomed | - | yes | yes | yes | Mac: its windows are macOS's in both looks. Elsewhere it stays on the desk that is drawn round it, and on a small screen it is all of it. |
| A thick text cursor (a preference) | yes | yes | yes | yes | |

## New versions

WriteNow had none of this.

| Feature | Mac | Linux | Windows | Web | Note |
|---|---|---|---|---|---|
| A new version comes without looking for it | yes | yes | yes | yes | Mac: WriteThen asks GitHub's page once a day, and sends nothing about the user or the documents; it says what is new, and installs it when the user agrees. It has to be in the Applications folder for that. A check box in the preferences switches it off. Windows: with the updates of the Microsoft Store, for whoever has it from there; the installer from the releases has to be downloaded again. Linux: with the system's updates, or Flatpak's, for whoever has the package or `WriteThen.flatpakref`; the user agrees to them as for other programs, and only GNOME Software installs a Flatpak's by itself. Ubuntu switches the source off when it goes over to its next version. Web: the page is always the newest. |
