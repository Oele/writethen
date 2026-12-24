#!/bin/bash
# I1: File ▸ Insert Document/Graphic… with a document. The sources are documents WriteThen wrote
# (and ST4b's, WriteNow's own), and a text file:
#   two      "Centred one", centred, Geneva 18 bold; "Times two", right-aligned, Times 14
#   one      "Centred only", centred, Geneva 18 bold
#   notes    two paragraphs with a footnote each, and a header brought in by a marker
#   breaks   three paragraphs, the second after a page break, the third kept
#   layout   two columns, a Page Wrap Factor of 30, Fractional Widths, a header and a footer from
#            the first page
#   styled   ST4b's source: "Source" in a paragraph style of its own, Imported, of 18 points
#   keyed    ST4's cmdkey: two paragraphs in Paragraph Style-1, of 18 points
#   usual    ST4's nextuse: "Alpha" in Paragraph Style-1, "Bravo" in Header Style
#   chars    ST4's addchar: two words in Character Style-1, 18 points bold italic
#   edit     ES1's editbody: "Alpha bravo." and an empty paragraph, Body Style of 18 points
#   grid     T1's midtext: a table between two words
#   words    a text file: two lines, an empty one, a fourth
#   quirks   a text file: lines ending in a space, a hyphen and a full stop, two empty lines in
#            a row, lines starting with a tab and with spaces, a Return at the end
# (Each starts with a letter of its own: typing a name in the file dialog on a busy machine may
# choose by the first letter alone.)
# MAIN is "Alpha bravo", Return, "Charlie" in a new document; the source goes in before "bravo"
# unless said otherwise. Each variant once after a fresh boot, logged (docs/I1/<v>.log),
# photographed (I1-<v>), saved after "#" was typed (<v>.wn).
#   mid one notes breaks layout styled keyed usual chars grid   those sources (mid: two)
#   words wordsyes   the text file, answering No and Yes to "have line breaks inserted?"
#   quirks quirksyes   that text file in an empty document, answering No and Yes
#   wordstimes wordsright   the text file before "bravo", that paragraph in a style of its own
#                  of Times 24, or right-aligned by hand with "Alpha" in bold
#   start end      two before "Alpha", after "Charlie"
#   empty          two in an empty document
#   sel            two with "bravo" selected
#   onestart       one before "Alpha"
#   clash          keyed, in a document whose own Paragraph Style-1 has 14 points, "Charlie" in it
#   clashchars     chars, in a document with "Charlie" in its own Character Style-1, underlined
#   keyedstart     keyed before "Alpha"; keyedsel with "bravo" selected
#   inkeyed        two in "Alpha bravo" just put in a style of its own of 18 points, which
#                  leaves the paragraph selected
#   intimes breakstimes   two and breaks before "bravo", that paragraph in a style of its own of
#                  Times 24
#   breaksright breaksbold    breaks before "bravo", that paragraph right-aligned by hand, or
#                  all of it in bold
#   breaksallbold  breaks before "bravo", all of the text in bold
#   breaksthird    breaks before "bravo", with a third paragraph "Delta" in bold
#   editbody       ES1's document whose Body Style has 18 points, before "bravo"
#   breaksstart    breaks before "Alpha"
#   keptin breakskept   two and breaks before "bravo", both paragraphs kept on the same page
#   notesafter     notes, in a document with a footnote of its own at its end
#   cell note head two in a table's cell, in a footnote, in a header
#   notescell notesnote noteshead    notes in those
#   gridcell gridnote gridhead       grid in those
#   layoutcell layoutnote layouthead layout in those
#   breakscell breaksnote breakshead breaks in those
#   undo           mid, then the Edit menu held open (I1-undo-menu) and Undo; no "#"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/I1
SHARED=$LAB/shared/I1
SOURCES=$LAB/sources/I1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "I1-$name-$1" > /dev/null; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
R=$HERE/target/release/examples/wnrewrite
make() { # make NAME TEXT OPTIONS...
  local n=$1; printf '%s' "$2" > "$SOURCES/$n.txt"; shift 2
  "$R" "$@" "$SOURCES/$n.txt" "$SOURCES/$n"
}
make two $'Geneva 18 bold center|Centred one\nTimes 14 right|Times two'
make one 'Geneva 18 bold center|Centred only'
make notes $'One^First note\nTwo^Second note' --odd-header 'Odd header'
make breaks $'Break one\n\fBreak two\n~Kept three'
make layout $'Setup one\nSetup two' --columns 2 --wrap 30 --fractional --header 'Its header' --footer 'Its footer'
cp "$LAB/docs/ST4b/source.wn" "$SOURCES/styled"
cp "$LAB/docs/ST4/cmdkey.wn" "$SOURCES/keyed"
cp "$LAB/docs/ST4/nextuse.wn" "$SOURCES/usual"
cp "$LAB/docs/ST4/addchar.wn" "$SOURCES/chars"
cp "$LAB/docs/ES1/editbody.wn" "$SOURCES/edit"
cp "$LAB/docs/T1/midtext.wn" "$SOURCES/grid"
printf 'Line one\rLine two\r\rLine four' > "$SOURCES/words"
printf 'one\rtwo \rthree-\rfour.\rfive\r\r\rsix\r\tseven\r  eight\rnine\r' > "$SOURCES/quirks"
for f in two one notes breaks layout styled keyed usual chars edit grid words quirks; do
  cp "$SOURCES/$f" "$SHARED/$f"
  if [ $f = words ] || [ $f = quirks ]; then printf 'TEXTttxt\001\000'; else printf 'nX^2nX^n\001\000'; fi > "$SHARED/.finf/$f"
  head -c 22 /dev/zero >> "$SHARED/.finf/$f"
done
insert() {
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:I1:$1" > /dev/null) || echo "$name: opendoc"
  printf 'insertdoc\t%s\n' "$1" >> "$M_LOG"; sleep 2; step inserted
}
MAIN='m type "Alpha bravo"; m key Return; m type Charlie; m click 107 72; sleep 0.8'
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  [ $name = undo ] || m type '#'
  sleep 0.5; unset M_LOG
  m move 790 590; sleep 0.5; m shot "I1-$name" > /dev/null
  "$H/savedoc" "I1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant mid "$MAIN" 'insert two'
variant one "$MAIN" 'insert one'
variant start "$MAIN" 'm click 74 72; sleep 0.8' 'insert two'
variant end "$MAIN" 'm click 300 88; sleep 0.8' 'insert two'
variant empty 'insert two'
variant sel "$MAIN" 'm dclick 120 72; sleep 0.8' 'insert two'
variant onestart "$MAIN" 'm click 74 72; sleep 0.8' 'insert one'
variant notes "$MAIN" 'insert notes'
variant notesafter "$MAIN" 'm click 300 88; sleep 0.8' 'm key shift+alt+n; sleep 1.5; m type Own; m key alt+d; sleep 1' \
  'm click 107 72; sleep 0.8' 'insert notes'
variant breaks "$MAIN" 'insert breaks'
variant layout "$MAIN" 'insert layout'
variant styled "$MAIN" 'insert styled'
variant keyed "$MAIN" 'insert keyed'
variant usual "$MAIN" 'insert usual'
variant chars "$MAIN" 'insert chars'
variant keyedstart "$MAIN" 'm click 74 72; sleep 0.8' 'insert keyed'
variant keyedsel "$MAIN" 'm dclick 120 72; sleep 0.8' 'insert keyed'
variant clash "$MAIN" 'm click 90 88; sleep 0.8; pstyle 123; size 75; m key Return; sleep 1.5' \
  'm click 107 72; sleep 0.8' 'insert keyed'
variant clashchars "$MAIN" 'm dclick 90 88; sleep 0.8; m key alt+u; cstyle 139; m key Return; sleep 1.5' \
  'm click 107 72; sleep 0.8' 'insert chars'
variant inkeyed "$MAIN" 'pstyle 123; size 91; m key Return; sleep 1.5' 'insert two'
TIMES='pstyle 123; m menu 252 9 290 155; sleep 0.5; size 107; m key Return; sleep 1.5; m click 134 78; sleep 0.8'
KEEP='m key alt+a; sleep 0.5; m key shift+alt+k; sleep 0.5; m click 107 72; sleep 0.8'
variant intimes "$MAIN" "$TIMES" 'insert two'
variant breakstimes "$MAIN" "$TIMES" 'insert breaks'
variant breaksright "$MAIN" 'm click 73 36; sleep 0.8; m click 168 53; sleep 0.5; m click 400 300; sleep 0.5; m click 400 300; sleep 0.8; m key Up; for _ in 1 2 3 4 5; do m key Right; done; sleep 0.5' \
  'insert breaks'
variant breaksbold "$MAIN" 'm tclick 90 72; sleep 0.5; m key alt+b; sleep 0.5; m click 110 72; sleep 0.8' 'insert breaks'
variant breaksallbold "$MAIN" 'm key alt+a; sleep 0.5; m key alt+b; sleep 0.5; m click 110 72; sleep 0.8' 'insert breaks'
variant breaksthird 'm type "Alpha bravo"; m key Return; m type Charlie; m key Return; m key alt+b; m type Delta; sleep 0.5; m click 107 72; sleep 0.8' 'insert breaks'
variant editbody "$MAIN" 'insert edit'
variant breaksstart "$MAIN" 'm click 74 72; sleep 0.8' 'insert breaks'
variant keptin "$MAIN" "$KEEP" 'insert two'
variant breakskept "$MAIN" "$KEEP" 'insert breaks'
variant grid "$MAIN" 'insert grid'
variant words "$MAIN" 'insert words' 'm key Return; sleep 1.5'
variant wordsyes "$MAIN" 'insert words' 'm click 400 267; sleep 1.5'
variant quirks 'insert quirks' 'm key Return; sleep 1.5'
variant quirksyes 'insert quirks' 'm click 400 267; sleep 1.5'
variant wordstimes "$MAIN" "$TIMES" 'insert words' 'm key Return; sleep 1.5'
variant wordsright "$MAIN" 'm dclick 90 72; m key alt+b; sleep 0.5; m click 107 72; sleep 0.5; m click 73 36; sleep 0.8; m click 168 53; sleep 0.5; m click 400 300; sleep 0.5; m click 400 300; sleep 0.8; m key Up; for _ in 1 2 3 4 5; do m key Right; done; sleep 0.5' \
  'insert words' 'm key Return; sleep 1.5'
variant cell 'm key alt+shift+t; sleep 1.5; m key Return; sleep 2' 'm type a' 'insert two'
variant note 'm type Alpha; m key shift+alt+n; sleep 1.5; m type Own' 'insert two'
variant head 'm type Alpha; m key shift+alt+h; sleep 2; m type Head' 'insert two'
CELL='m key alt+shift+t; sleep 1.5; m key Return; sleep 2; m type a'
NOTE='m type Alpha; m key shift+alt+n; sleep 1.5; m type Own'
HEAD='m type Alpha; m key shift+alt+h; sleep 2; m type Head'
for source in notes grid layout breaks; do
  variant ${source}cell "$CELL" "insert $source"
  variant ${source}note "$NOTE" "insert $source"
  variant ${source}head "$HEAD" "insert $source"
done
variant undo "$MAIN" 'insert two' 'm hold 90 9 I1-undo-menu > /dev/null' 'm key alt+z'
"$H/wn" stop > /dev/null
