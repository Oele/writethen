# Checking spelling

Edit ▸ Check Spelling… (⌘E) opens a window at the top of the screen, over the document: buttons Check, Ignore, Learn, Forget, Load…, a check box "Check after replace" (on), and a line for the suggestions. Observed in WriteNow 4.0.2 on System 7.5.5; experiment SP1 clicked through it on short texts, each variant once (eleven in one boot, two of them again in a second).

- The window takes no keys: Return goes into the document (return). While it is in front, Format, Custom, Font, Size and Style are dimmed.
- Opening it checks nothing while there is only an insertion point. With text selected it goes to the first misspelled word in the selection at once (selected: "jmps over the").
- Check goes from the insertion point, or from the word found last, to the next word it does not know and selects it, on past the end of the text to its beginning (check, middle). With nothing found it says "No more misspelled words were found." and leaves the selection as it was (clean).
- The suggestions stand in the line as buttons: "quick" for "quikc", "amps", "imps" and "jumps" for "jmps"; a capital comes back in them ("Ted", "Ten", "The" … for "Teh"). Without any it says "No guesses." (learn).
- Ignore passes over that word for good and goes on to the next (ignore: the second "quikc" is not shown any more).
- Learn does the same and remembers the word: after Learn on "Smorf", "smorf" and "SMORF" are known too, also in the next document (learn, forget).
- Forget takes a word away again: after it "Smorf" is found with "No guesses." (forget).
- Words are parted at a hyphen, a slash and a comma: of "well-knwon", "and/orr" and "one,twoo" it selects "knwon", "orr" and "twoo". A soft hyphen does not part a word (parts).
- Words in capitals or with digits in them are looked up like others: it stopped at "HTML", "ABCD" (with "ABED" for a guess), "McFoo", "3rd" and "x2"; "don't" and "isn't" it knows, "dont" and the "co" of "co-op" not (kinds). The suggestions take a second line when there are many.
- A word typed twice in a row is not pointed out (twice).

## Open questions

- What it makes of abbreviations with full stops.
- What the suggestion buttons do with "Check after replace" on and off; Load…; which word Forget takes without a selection.
- Which story it checks when the document has notes, headers and tables.

## Experiments

- SP1: [experiments/SP1-spelling.sh](../experiments/SP1-spelling.sh)
