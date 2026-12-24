#!/bin/bash
# M5: which menu items are dimmed and which are ticked, in each view and with what is selected. Each
# state starts from a fresh WriteNow; every menu is held open and photographed (M5-<state>-file, -edit,
# -format, -custom, -font, -size, -style, -view, and -para and -char, the submenus of Custom).
#   text       "one two", the insertion point behind it; selected: "two" selected
#   mixed      "one" in Geneva 12, "two" in Times 18, bold, underlined and raised, all selected;
#              mixedback: the other way round
#   head, headsel   in a new header, "head two"; "two" selected
#   note, notesel   in a new footnote; notesall: two notes, all selected
#   cell, cellsel   in the first cell of a new table; cells: all its cells chosen; headcell: in a cell of
#              a table in a header
#   docnote    in the main text, where there are a header and a note
#   line       a horizontal line, clicked
#   ruler      the ruler to the front (⌘R)
#   copied     after Copy Ruler and Copy Font-Size-Style
#   find, spelling, clipboard   that window in front, with "two" selected in the document
#   saved      a document that was just saved; none: no document
#   two        two documents
# Give states to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/M5
mkdir -p "$OUT"
m() { "$H/m" "$@"; }
ONLY=" $* "
hold() { m hold $2 9 "M5-$name-$1" "${@:3}" > /dev/null || echo "$name: no $1 menu"; sleep 0.3; }
state() {
  local step; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.4; m shot "M5-$name" > /dev/null
  hold file 53; hold edit 90; hold format 139; hold custom 200; hold font 252; hold size 295; hold style 336; hold view 382
  hold para 200 240 123; hold char 200 240 139
  echo "$name done"
}
TWO='m type "one two"' WORD='m key super+shift+Left' D='m key alt+d; sleep 1'
TABLE='m key Return; m key alt+shift+t; sleep 1; m key Return; sleep 1.5'
LOOK='m menu 252 9 262 155; sleep 0.5; m menu 295 9 300 91; sleep 0.5; m key alt+b alt+u alt+h'
state text "$TWO"
state selected "$TWO" "$WORD"
state mixed 'm type "one "' "$LOOK" 'm type two; m key alt+a'
state mixedback "$LOOK" 'm type "two "; m key alt+t; sleep 0.3; m menu 252 9 262 59; sleep 0.5; m menu 295 9 300 59; sleep 0.5; m type one; m key alt+a'
state head "$TWO" 'm key alt+shift+h; sleep 1; m type "head two"'
state headsel "$TWO" 'm key alt+shift+h; sleep 1; m type "head two"' "$WORD"
state note "$TWO" 'm key alt+shift+n; sleep 1; m type "note two"'
state notesel "$TWO" 'm key alt+shift+n; sleep 1; m type "note two"' "$WORD"
state notesall "$TWO" 'm key alt+shift+n; sleep 1; m type One' "$D" 'm type " end"; m key alt+shift+n; sleep 1; m type Two; m key alt+a'
state cell "$TWO" "$TABLE" 'm type "in cell"'
state cellsel "$TWO" "$TABLE" 'm type "in cell"' "$WORD"
state cells "$TWO" "$TABLE" 'm type "in cell"; m drag 120 91 400 112'
state headcell "$TWO" 'm key alt+shift+h; sleep 1; m type head' "$TABLE" 'm type "in cell"'
state docnote "$TWO" 'm key alt+shift+h; sleep 1; m type head' "$D" 'm key alt+shift+n; sleep 1; m type note' "$D"
state line "$TWO" 'm key Return; m menu 139 9 160 203; sleep 1.5; m key Return; sleep 1; m click 300 95'
state ruler "$TWO" "$WORD" 'm key alt+r; sleep 0.5'
state copied "$TWO" 'm key alt+1 alt+3; sleep 0.5'
state find "$TWO" "$WORD" 'm key alt+f; sleep 1.5'
state spelling "$TWO" "$WORD" 'm key alt+e; sleep 1.5'
state clipboard "$TWO" "$WORD" 'm menu 90 9 110 267; sleep 1.5'
state saved "$TWO" '(unset M_LOG; "$H/savedoc" "M5 saved" "$OUT/saved.wn" > /dev/null)'
state none '(unset M_LOG; m close)'
state two "$TWO" 'm key alt+n; sleep 1.5; m type three'
"$H/wn" stop > /dev/null
