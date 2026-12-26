# Checking spelling

Edit ▸ Check Spelling… (⌘E) opens a window at the top of the screen, over the document: buttons Check, Ignore, Learn, Forget, Load…, a check box "Check after replace" (on), and a line for the suggestions. Observed in WriteNow 4.0.2 on System 7.5.5; experiment SP1 clicked through it on short texts, each variant once (eleven in one boot, two of them again in a second). SP2 collected the guesses for 48 words, SP3 tried the guesses' buttons, marks between words, and headers, notes and tables (eleven variants), and SP4 several headers and notes, selections and Forget (fourteen variants), each once.

- The window takes no keys: Return goes into the document (return). While it is in front, Format, Custom, Font, Size and Style are dimmed, and Check Spelling… reads "Check Next" (experiment M5, spec/menus.md).
- Opening it checks nothing while there is only an insertion point. With text selected it takes the first word that has some of it and shows its guesses at once: "jmps" of "jmps over the" (selected), and "brown" with only its "ro" selected (SP4 rightpart). That word may be right, and then it stands before its guesses as a dimmed button: "The" with "Tie", "Then", "She" … of "The brown quikc", where Check then went on to "quikc" (rightfirst, rightend). A click on one of the guesses puts it in the place of the right word and goes on (rightone). A word that Ignore has passed over is shown as a wrong one (closed). Of several notes or cells it is the first word of the first one (notesall, chosen).
- Check goes from the insertion point, or from the word found last, to the next word it does not know and selects it, on past the end of the text to its beginning (check, middle), and to the same word again if it is the only one (forget). It goes through the whole document: from a table's cell after the main text to the header a marker brought in, then to the footnote, then to the start of the main text and the cell, each time changing to the view that shows it (SP3 stories). Several headers and footers come in the order Header/Footer View shows them, that of their markers, and then the notes; a table's cells come after the text above it, in headers and notes too (SP4 heads, cells). In the note it selected the note's number along with its first word. With nothing found it says "No more misspelled words were found." and leaves the selection as it was (clean).
- A click on a guess puts it in the place of the word, and the search goes on ("quick", then "jmps" selected; SP3 guess). When nothing more is wrong the word put in stays selected. With "Check after replace" off the search does not go on: the word put in stays selected and the guess is dimmed (guessoff). The Edit menu then says "Undo Replace" (guessundo).
- The guesses are the words one change away: two letters swapped, a letter too many or too few, or another letter in one place. That goes for all 250 guesses SP2 and SP3 showed for 43 words, and words further off had none ("seperatly", "enuf", "thequick", "exsistance"). Their order is neither alphabetical nor by the kind of change ("Ted", "Ten", "Tee", "The", "Tech", "Teth", "Tea" for "Teh"), but the same however the word is written. There are at most two lines of them; 20 for "com".
- A word with a capital gets guesses with one, a word in capitals gets them in capitals: "Quick" for "Quikc", "QUICK" for "QUIKC" (SP3 guesscap). The dictionary has names in lower case ("ibm", "jim", "mabel"), so that capitals do not matter.
- The suggestions stand in the line as buttons: "quick" for "quikc", "amps", "imps" and "jumps" for "jmps"; a capital comes back in them ("Ted", "Ten", "The" … for "Teh"). Without any it says "No guesses." (learn).
- Ignore passes over that word for good and goes on to the next (ignore: the second "quikc" is not shown any more), but not in the next document (SP3 ignored: after the window was closed and another document made, "quikc" was found again). It holds after the window is closed and opened again (SP4 closed).
- Learn does the same and remembers the word: after Learn on "Smorf", "smorf" and "SMORF" are known too, also in the next document (learn, forget).
- Forget takes a word away again: after it "Smorf" is found with "No guesses." (forget). It does so with a word of the dictionary too: "house" was wrong from then on (SP4 forgetword), also in the next document, until Learn (forgetnew), and no longer a guess for "hous" (forgetguess).
- With the insertion point before a word Forget takes that word (forget).
- A number is right ("5" of "$5", "100" of "100%"), "1990s" is not. Single letters are words of which it knows "a", "i", "t" and "x": of "e.g. A.B. U.S.A." it selected "e", "g", "B", "U" and "S" (SP3 marks, abbrev).
- Words are also parted at full stops, underscores, brackets and @ (marks, abbrev). An apostrophe between letters belongs to the word: "dog's", "dogs'", "it's", "o'clock" and "John's" are right, and so are words in quotation marks (quotes); "wrod's" is wrong as a whole and has no guesses.
- Load… opens the system's standard open dialog without a list of kinds of document (load).
- Words are parted at a hyphen, a slash and a comma: of "well-knwon", "and/orr" and "one,twoo" it selects "knwon", "orr" and "twoo". A soft hyphen does not part a word (parts).
- Words in capitals or with digits in them are looked up like others: it stopped at "HTML", "ABCD" (with "ABED" for a guess), "McFoo", "3rd" and "x2"; "don't" and "isn't" it knows, "dont" and the "co" of "co-op" not (kinds). The suggestions take a second line when there are many.
- A word typed twice in a row is not pointed out (twice).

## Left out

- What Load… takes: another of WriteNow's dictionaries, which nobody has. WriteThen's takes a list of words (below).

## WriteThen

WriteNow's dictionary is not used. The words come from SCOWL, a free list of 73,700 English words ([words/](../words/)), so which words are right and which guesses there are differs. The guesses follow the rule above, with the apostrophe as a letter ("don't" for "dont"), and stand in order: letters swapped, a letter put in, a letter left out, another letter, each by the alphabet. The number before a note is not selected with its first word. Learned and forgotten words are kept for good. The window leaves the keyboard to the document, so there is no telling whether it is in front: ⌘E is Check Next as long as the word it showed last is selected. Load… opens a text with a word on each line, in any order and with any capitals; those words are then right too, and guesses. It is refused when more than one line in ten is not a single word.

### Dutch (WriteThen's own)

The list says which language it is ([words/dutch.txt](../words/dutch.txt), 223,900 lines), and the core has rules for each. Dutch differs in this:

- **Compounds.** Dutch writes them as one word and makes new ones all the time. So a word is right too if it is one or two first parts and a last part, from the marks in the list. [words/make_dutch.py](../words/make_dutch.py) finds the parts in the list itself, which has some 185,000 compounds, with the letters they have between them: "stads" and "regerings" are first parts, "regering" is none. A part that lets many slips pass is left out. A joint of two vowels that would be read as one is wrong ("mediaaandacht").
- **Capitals count.** "amsterdam" and "nederlandse" are wrong, "AMSTERDAM" is right, and so are "IJs" and "ijs" but not "Ijs". A word in a list of the user's is right however it is written, as in English. A capital goes without its letter's accent: "Eén" is as right as "één", "eén" is not.
- **An apostrophe** before an s is right after a single vowel ("foto's", "baby's") and after letters without one ("tv's"), not elsewhere ("tafel's", "cadeau's").
- **A loose 's or 't** is right with its apostrophe before it ("’s avonds", "’t"). With the apostrophe behind it, or a genitive without any, it is one wrong word; the first guess for "s’avonds" and "savonds" is "’s avonds", with a capital "’s Avonds", and for "t’is" it is "’t is".
- **Numbers** may end in e, de or ste ("20ste"), and a first part may end in a hyphen ("veiligheids- en gezondheidsregels").
- **The guesses** begin with two letters swapped, then come the words that sound alike (d and t, ei and ij, ou and au, ch and g, a letter once or twice, "fotos" and "foto's", a letter with and without its accent), then the three other changes of one letter, as in English. If none of these is a word, two things that sound alike are changed ("accomodatie"). Compounds that are not in the list stand behind the words that are: "burgermeester" is one letter away from "burgemeester", and from "burgermeesterm" and "burgermeestoer" too. Names come last, but a longer word that lacks only its capital does not.

Measured over 1.75 million words of Dutch text (Wikipedia and Wikinews), and 15,000 of its words with a letter left out, doubled or swapped with the next one:

| | The list alone, capitals or not | The list alone | With the parts |
|---|---|---|---|
| right words called wrong, without those that have a capital | 1.36% | 1.43% | 0.90% |
| the same, in the news only | | 0.79% | 0.42% |
| slips found | 90.0% | 91.3% | 91.2% |
| slips found in words of ten letters and more | 99.0% | 99.0% | 98.5% |

What is still called wrong is nearly all foreign words, terms and names. Of the slips that are not found most are other words. Of the slips found, the right word is the first guess for 90%, and among the first five for 98.7%; for the 3,500 mistakes that OpenTaal lists, 77% and 86%. (`against_large_texts` in core/src/spelling/dutch/tests.rs measures it again.)

A right click gives no guesses in a paragraph that is in another language. It is one if more than a third of its other words are unknown, and at least two, counting only words of four letters and more without a capital: "de", "in" and "was" are words in both languages. With the list of its own language that took 0.08% of 6,000 Dutch paragraphs for another, and 0.04% of 4,700 English ones; with the other list it knew 99.98% and 98.9% of them for what they are.

### In more than one language (WriteThen's own)

The language can be chosen. Until it is, each paragraph goes by the list that knows more of its words, without its words with a capital, which may be names, unless the others do not tell. Where that does not tell either ("12", "water") it is the language of the paragraph before in the document, and at its start that of WriteThen's own texts. What was learned, ignored and forgotten is so in all of them, and so are the words of the user's list.

Measured over 6,000 paragraphs of Dutch and 4,700 of English (Wikipedia and Wikinews), and over their first words alone:

| The language found | Dutch | English |
|---|---|---|
| in whole paragraphs | 100% | 100% |
| in the first twelve words | 99.9% | 99.1% |
| in the first six | 99.2% | 92.7% |
| in the first four | 93.8% | 83.2% |
| in the first two | 67.6% | 58.7% |

Most of the rest were ties, which the paragraph before decides. The wrong list knew more for 0.8% of the English sixes, and never for more than 1.6%.

The words of the other language are read, and on the web fetched, only when a text calls for them: when Check Spelling opens on a document with a paragraph that is in another language by the rule above, when Check stops in one, or at a right click in one. On the web and in the program for Linux and Windows, which shows the same page, that right click does not wait for them: the guesses are there at the next.

## Experiments

- SP1: [experiments/SP1-spelling.sh](../experiments/SP1-spelling.sh)
- SP2: [experiments/SP2-guesses.sh](../experiments/SP2-guesses.sh)
- SP3: [experiments/SP3-spelling-window.sh](../experiments/SP3-spelling-window.sh)
- SP4: [experiments/SP4-spelling-everywhere.sh](../experiments/SP4-spelling-everywhere.sh)
