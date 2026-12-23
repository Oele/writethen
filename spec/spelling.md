# Checking spelling

Edit ▸ Check Spelling… (⌘E) opens a window at the top of the screen, over the document: buttons Check, Ignore, Learn, Forget, Load…, a check box "Check after replace" (on), and a line for the suggestions. Observed in WriteNow 4.0.2 on System 7.5.5; experiment SP1 clicked through it on short texts, each variant once (eleven in one boot, two of them again in a second). SP2 collected the guesses for 48 words, and SP3 tried the guesses' buttons, marks between words, and headers, notes and tables (eleven variants), each once.

- The window takes no keys: Return goes into the document (return). While it is in front, Format, Custom, Font, Size and Style are dimmed.
- Opening it checks nothing while there is only an insertion point. With text selected it goes to the first misspelled word in the selection at once (selected: "jmps over the").
- Check goes from the insertion point, or from the word found last, to the next word it does not know and selects it, on past the end of the text to its beginning (check, middle), and to the same word again if it is the only one (forget). It goes through the whole document: from a table's cell after the main text to the header a marker brought in, then to the footnote, then to the start of the main text and the cell, each time changing to the view that shows it (SP3 stories). In the note it selected the note's number along with its first word. With nothing found it says "No more misspelled words were found." and leaves the selection as it was (clean).
- A click on a guess puts it in the place of the word, and the search goes on ("quick", then "jmps" selected; SP3 guess). When nothing more is wrong the word put in stays selected. With "Check after replace" off the search does not go on: the word put in stays selected and the guess is dimmed (guessoff). The Edit menu then says "Undo Replace" (guessundo).
- The guesses are the words one change away: two letters swapped, a letter too many or too few, or another letter in one place. That goes for all 250 guesses SP2 and SP3 showed for 43 words, and words further off had none ("seperatly", "enuf", "thequick", "exsistance"). Their order is neither alphabetical nor by the kind of change ("Ted", "Ten", "Tee", "The", "Tech", "Teth", "Tea" for "Teh"), but the same however the word is written. There are at most two lines of them; 20 for "com".
- A word with a capital gets guesses with one, a word in capitals gets them in capitals: "Quick" for "Quikc", "QUICK" for "QUIKC" (SP3 guesscap). The dictionary has names in lower case ("ibm", "jim", "mabel"), so that capitals do not matter.
- The suggestions stand in the line as buttons: "quick" for "quikc", "amps", "imps" and "jumps" for "jmps"; a capital comes back in them ("Ted", "Ten", "The" … for "Teh"). Without any it says "No guesses." (learn).
- Ignore passes over that word for good and goes on to the next (ignore: the second "quikc" is not shown any more), but not in the next document (SP3 ignored: after the window was closed and another document made, "quikc" was found again).
- Learn does the same and remembers the word: after Learn on "Smorf", "smorf" and "SMORF" are known too, also in the next document (learn, forget).
- Forget takes a word away again: after it "Smorf" is found with "No guesses." (forget).
- With the insertion point before a word Forget takes that word (forget).
- A number is right ("5" of "$5", "100" of "100%"), "1990s" is not. Single letters are words of which it knows "a", "i", "t" and "x": of "e.g. A.B. U.S.A." it selected "e", "g", "B", "U" and "S" (SP3 marks, abbrev).
- Words are also parted at full stops, underscores, brackets and @ (marks, abbrev). An apostrophe between letters belongs to the word: "dog's", "dogs'", "it's", "o'clock" and "John's" are right, and so are words in quotation marks (quotes); "wrod's" is wrong as a whole and has no guesses.
- Load… opens the system's standard open dialog without a list of kinds of document (load).
- Words are parted at a hyphen, a slash and a comma: of "well-knwon", "and/orr" and "one,twoo" it selects "knwon", "orr" and "twoo". A soft hyphen does not part a word (parts).
- Words in capitals or with digits in them are looked up like others: it stopped at "HTML", "ABCD" (with "ABED" for a guess), "McFoo", "3rd" and "x2"; "don't" and "isn't" it knows, "dont" and the "co" of "co-op" not (kinds). The suggestions take a second line when there are many.
- A word typed twice in a row is not pointed out (twice).

## Open questions

- What Load… takes, and whether Forget can take away one of the dictionary's own words (in the core it cannot).
- In which order Check goes through several headers and footers (the core: in the order Header/Footer View shows them, between the main text and the notes).
- Whether Ignore holds when only the window is closed (in the core it does, for the document).

## WriteThen

WriteNow's dictionary is not used. The words come from SCOWL, a free list of 73,700 English words ([words/](../words/)), so which words are right and which guesses there are differs. The guesses follow the rule above, with the apostrophe as a letter ("don't" for "dont"), and stand in order: letters swapped, a letter put in, a letter left out, another letter, each by the alphabet. The number before a note is not selected with its first word. Load… opens a text with a word on each line, in any order and with any capitals; those words are then right too, and guesses. It is refused when more than one line in ten is not a single word.

## Experiments

- SP1: [experiments/SP1-spelling.sh](../experiments/SP1-spelling.sh)
- SP2: [experiments/SP2-guesses.sh](../experiments/SP2-guesses.sh)
- SP3: [experiments/SP3-spelling-window.sh](../experiments/SP3-spelling-window.sh)
