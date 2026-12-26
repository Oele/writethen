# The languages

WriteThen is written in English. A text of its own is looked up in one of the tables here where it
comes on the screen: by the Mac application and the web page through the C interface (`wt_say`), by
the Linux and Windows shells and by the core itself with `writethen_core::words`. English is what the
program says where a table has nothing, and what a document has in its file whatever the language: the
names of WriteNow's own styles are translated on the screen only.

**Another language** is another table: `i18n/xx.json`, and its line in `TABLES` in `core/src/words.rs`.
What the systems say of WriteThen themselves is in their own files: `mac/xx.lproj`, the lines with `nl` in
`desktop/package/`, `[Languages]` in `desktop/windows/writethen.iss`, and `desktop/windows/store/strings/`
with a `Resource` in the manifest beside it. Copy `nl.json` and translate what
is on the right; the preferences show it by the name under `English [name]`. The tests in
`core/tests/words.rs` say what is missing.

## How a table is written

- `"Cut": "Knip"`: the English text, to the letter, and the translation. Where a Mac has other words
  than Windows and Linux, there are two: `"Cut": ["Knippen", "Knip"]`, the Mac's last. The page in a
  browser takes those of the computer it is on.
- **A colon or three dots at the end** can be left out: `"Columns"` serves `"Columns:"` too. An entry that has them
  itself goes before one without.
- Texts are kept together by where they are shown; the names of the groups are for people only.
- **Something filled in** is `{1}`, `{2}` and so on, in the order in which the English has them:
  `"Page {1} of {2}": "Pagina {1} van {2}"`. In the translation `{1 number}` writes a decimal point as
  the language does, `{1 text}` looks up what is filled in as well, `{1 step}` does so in that context,
  and `{1 Step}` gives it a capital: `"Undo {1}": "{1 Step} ongedaan maken"`.
- **A word that means more than one thing** has its context after it: `"Copy [step]"` is what Undo
  undoes, `"Copy"` the command. A context that has no line of its own takes the plain one.
- `. [decimals]` is the decimal sign, `{1}, {2} {3}, {4} [date]` the form of "Wed, Dec 23, 2026", and
  `{1}:{2} [24 hours]` is there for a language that has no AM and PM.

What a user wrote, such as a file's name or a style's, is no text of the program's and is not looked
up, nor are the commands of a merge («IF», «SET»).

## The guide

The guide in another language is in `docs/guide/xx/`, with a page for each English one of the same name; its first page
has to be there, and in place of a page that is not there yet the reader gets the English one. What stands round
the pages is in `docs/guide/build.sh`, and what is written in the pictures in `docs/guide/pictures.mjs`. That makes
the two pictures of the window that asks for a look as well, `web/page/look-modern-xx.png` and `look-classic-xx.png`:
`docs/guide/pictures.sh look-modern look-classic`.

- Say it as somebody would who writes in that language, and not word for word. What the pages do have in common is
  tested: the commands, the buttons, the keys, the links and the pictures (`web/tests/guide.test.mjs`).
- Commands have the names that a Mac has, because the Mac application runs no scripts in the guide. Where the others
  say it in another way, that is beside it: `<b data-elsewhere="Bestand ▸ Opslaan">Archief ▸ Bewaar</b>`.
- The first line of a page has git's name for the English text that it follows. `docs/guide/behind.sh` shows what has
  changed in English since, and `docs/guide/behind.sh nl/find` marks a page as good again.
