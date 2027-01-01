# Opening a WordPerfect document with Docmeleon

This desktop integration experiment imports WordPerfect 5.0 and 5.1 documents
for editing in WriteThen. Docmeleon reads the original and writes a WriteNow 4
document. WriteThen's own reader opens those bytes before the importer creates
the new file. The original can have any extension, or none.

From the WriteThen repository, use the paths of an original and a new copy:

```sh
cargo run --locked --manifest-path experiments/docmeleon/Cargo.toml -- letter.wp letter.wn
```

Open `letter.wn` in WriteThen. The importer refuses a destination that already
exists. On the terminal it reports what changed when reading WordPerfect and
when writing WriteNow. Each report gives the kind of change, how often it
occurred and where it first occurred. For example, a WordPerfect graphic may
be dropped when writing WriteNow.

The experiment pins Docmeleon to a public revision and has its own Cargo
workspace. The desktop applications still use their usual readers. Run the
importer's tests with:

```sh
cargo test --locked --manifest-path experiments/docmeleon/Cargo.toml
```

## What was tried

Docmeleon read 30 WordPerfect 5.0 and 40 WordPerfect 5.1 files. We compared
its model with the main text that WriteThen read back, following table cells
in reading order. Text including punctuation and whitespace matched in 66
files. Four files with tables differed only in line breaks. All 65 footnotes
kept their letters and digits in order.

Ten picture placements in six files were lost when writing WriteNow. The
importer reported them and produced editable copies for 69 of the 70 files.
One file contained only a graphic. The importer reported why it could not
produce a useful copy and left the destination vacant. In a separate trial
using DOCX for transfer, WriteThen read five of the ten pictures after image
conversion. The five SVG pictures appeared as text labels.

On Linux, build 937 opened copies of two real WordPerfect documents,
including one with three tables and a footnote. In each, we added text,
saved under a new name and reopened the edited file. The complete edited
text matched what was on screen before saving. Both WordPerfect originals
and their first native copies kept their original bytes.

For **File > Open**, the desktop applications need to run an import away from
the window's event loop and allow cancellation. A successful import should
open as a new document and show the reported losses. Saving an edit should
ask where the user wants the new file.
