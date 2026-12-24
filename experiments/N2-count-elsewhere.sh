#!/bin/bash
# N2: what N1 left open about Edit ▸ Count… (spec/count.md). Each variant starts from a fresh WriteNow,
# types its text, chooses Count… and photographs the dialog (N2-<v>); logged (docs/N2/<v>.log). The
# numbers were read by eye.
#   tis, dogs, rock   "'tis so", "dogs' tails", "rock 'n' roll"
#   signs      a document of WriteThen's, "xÊy", "xéy" twice, "xµy" 4 times, "xπy" 8, "xßy" 16, "x™y" 32
#   head, foot, note   "one two" with "three" in a header, a footer or a note, counted in Document View
#   headview, noteview   the same in the header's or the note's view
#   notesel    "three four" in a note, "four" selected
#   notesall   two notes, all selected with ⌘A
#   cellcaret  "one two", a table of 2 by 2 with "in cell" in the first cell, the insertion point there
#   cellsel    the same, "cell" selected
#   cells      a table of 2 by 2, "one" and "two" in its first two cells, all of its cells chosen
#   all        "one two", a table with "in cell", all selected with ⌘A from the text
#   page, date, marker, line, column   what else a text may hold: a page number, a date as fixed text and
#              as one that is updated, a horizontal line and a column break between "one" and "two"
#   page10     a document of WriteThen's, "one", a page number and "two", from page 10
#   allone, alltwo, allnote, allcell   ⌘A in a text of one paragraph, of two, in a note, in a cell
#   shifted    two paragraphs selected with ⇧⌘↓; triple: the first of them with three clicks
#   allhead    ⌘A in a header; notekeys: all of a note, with ⇧⌘↑ from its end; notelast: the second of a
#              note's two paragraphs, with ⇧⌘←; tabcell: a cell's text, with Tab
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
PY=${WRITETHEN_PYTHON:-python3}
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/N2
SHARED=$LAB/shared/N2
SOURCES=$LAB/sources/N2
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
if [ ! -s "$SOURCES/signs" ]; then
  "$PY" -c 'import sys
print(" ".join(" ".join(["x" + c + "y"] * n) for c, n in zip("ÊéµπßX", (1, 2, 4, 8, 16, 32))).replace("X", "™"), end="")' > "$SOURCES/signs.txt"
  (cd "$HERE/core" && cargo run -q --release --example wnrewrite -- "$SOURCES/signs.txt" "$SOURCES/signs")
fi
if [ ! -s "$SOURCES/page10" ]; then
  "$PY" -c 'print("one\ue010two", end="")' > "$SOURCES/page10.txt"
  (cd "$HERE/core" && cargo run -q --release --example wnrewrite -- --start 10 "$SOURCES/page10.txt" "$SOURCES/page10")
fi
[ -z "${N2_FILES:-}" ] || exit 0
shot() { (unset M_LOG; m move 790 590; sleep 0.4; m shot "N2-$name$1" > /dev/null); }
variant() {
  local step; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  shot -1; m menu 90 9 110 219; sleep 1.5; shot ''; m key Return; sleep 0.5
  echo "$name done"
}
D='m key alt+d; sleep 1'
TABLE='m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1.5'
variant tis "m type \"'tis so\""
variant dogs "m type \"dogs' tails\""
variant rock "m type \"rock 'n' roll\""
variant head 'm type "one two"; m key alt+shift+h; sleep 1; m type three' "$D"
variant foot 'm type "one two"; m key alt+shift+f; sleep 1; m type three' "$D"
variant note 'm type "one two"; m key alt+shift+n; sleep 1; m type three' "$D"
variant headview 'm type "one two"; m key alt+shift+h; sleep 1; m type three'
variant noteview 'm type "one two"; m key alt+shift+n; sleep 1; m type three'
variant notesel 'm type "one two"; m key alt+shift+n; sleep 1; m type "three four"; m key super+shift+Left'
variant notesall 'm type "one two"; m key alt+shift+n; sleep 1; m type three' "$D" 'm type " five"; m key alt+shift+n; sleep 1; m type "four six"; m key alt+a'
variant cellcaret 'm type "one two"' "$TABLE" 'm type "in cell"'
variant cellsel 'm type "one two"' "$TABLE" 'm type "in cell"; m key super+shift+Left'
variant cells 'm type "zero"' "$TABLE" 'm type one; m key Tab; m type two; sleep 0.5; m drag 120 91 400 112; sleep 1'
variant all 'm type "one two"' "$TABLE" 'm type "in cell"' 'm click 300 72; m key alt+a'
variant page 'm type one; m menu 139 9 160 139; sleep 0.5; m type two'
variant date 'm type "one "; m menu 139 9 160 155; sleep 1.5; m key Return; sleep 1; m type " two"'
variant marker 'm type "one "; m menu 139 9 160 155; sleep 1.5; m click 363 244; sleep 0.5; m key Return; sleep 1; m type " two"'
variant line 'm type one; m menu 139 9 160 203; sleep 1.5; m key Return; sleep 1; m type two'
variant column 'm type one; m menu 139 9 160 251; sleep 1; m type two'
variant allone 'm type "one two"; m key alt+a'
variant alltwo 'm type one; m key Return; m type two; m key alt+a'
variant allnote 'm type "one two"; m key alt+shift+n; sleep 1; m type "three four"; m key alt+a'
variant allcell 'm type zero' "$TABLE" 'm type "in cell"; m key alt+a'
variant shifted 'm type one; m key Return; m type two; m key alt+Up; m key alt+shift+Down'
variant triple 'm type one; m key Return; m type two; m tclick 80 72'
variant allhead 'm type "one two"; m key alt+shift+h; sleep 1; m type "three four"; m key alt+a'
variant notekeys 'm type "one two"; m key alt+shift+n; sleep 1; m type "three four"; m key alt+shift+Up'
variant notelast 'm type "one two"; m key alt+shift+n; sleep 1; m type three; m key Return; m type "four five"; m key alt+shift+Left'
variant tabcell 'm type zero' "$TABLE" 'm type "in cell"; m key Tab; m key shift+Tab'
opened() { # a document of WriteThen's
  name=$1
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$name" "$SHARED/$name"; printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$name"
  head -c 22 /dev/zero >> "$SHARED/.finf/$name"
  "$H/opendoc" "Unix:N2:$name"; sleep 3
  shot -1; m menu 90 9 110 219; sleep 1.5; shot ''; m key Return; sleep 0.5
  echo "$name done"
}
opened signs
opened page10
"$H/wn" stop > /dev/null
