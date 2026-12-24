#!/bin/bash
# T20: what was left open about tables and what stands beside them (spec/tables.md, spec/mouse.md,
# spec/editing.md). Each variant starts from a fresh WriteNow, is photographed after each step
# (T20-<v>-1, -2, …), logged and saved as docs/T20/<v>.wn.
# Text to Table with all of the text selected (⌘A) that has in it:
#   note, line, header     a footnote, a horizontal line, a header's marker between "one" and "two"
#   break, column          a page break, a column break between two paragraphs
#   table                  a table, between "above" and "below"
#   tableabove             only the line "a<Tab>b" below a table selected
#   tabletwice             "a<Tab>b", then a line below that table, made into a second one
#   tablegone              as tableabove, the table above deleted first (Backspace over it)
#   tablenew               a table made, then "a<Tab>b" in a new document
#   tabletwicenew          "a<Tab>b" made into a table, and the same in a new document
#   tableundo              a table made and ⌘Z, then "a<Tab>b"
# In a table of 3 by 3 with four cells chosen, B2 to C3, then "#":
#   chosenup, chosendown, chosentab, chosenback   ↑, ↓, Tab, ⇧Tab
# Drags in the text, then "#":
#   dragtable    from "alpha" to the right of the end of the line before a table
#   dragin       from "alpha" into the table's first cell
#   dragcolumn, dragpage   as dragtable, before a column break, a page break
#   dragdeep, dragright    as dragin, into the last of three rows; into the second column
#   dragup, dragupdeep     from "below", under the table, up into its last row; into its first
#   shiftin, shiftup       a click in "alpha", or in "below", then a Shift-click in the table
#   dragbig, bigup         as dragdeep and dragup, a table of six rows and its middle
#   keysup, keysdown       from "bel|ow" ⇧↑ three times, from "alp|ha" ⇧↓ three times
#   keyup1, keydown1       the same, one ⇧↑ or ⇧↓ and "#"
#   keyleft, keyright      ⇧← from before "below", ⇧→ from the end of "alpha bravo", then "#"
#   upcopy                 as dragup, then Copy, a click below and Paste
#   upback, upbold         as dragup, then Backspace; then Bold
# Keep on Same Page:
#   keepafter    in the paragraph after a table; keepnear: before it; keepall: both and the table
# How many rows fit:
#   rows28 to rows33   Insert Table with 2 columns and as many rows
#   rowsup             a table of 30 rows, then Tab from its last cell four times, a row more each time
#   rowsup29           the same from 29 rows
#   rowstool           a table of 30 rows, then tool 2
#   rowstext           a table of 30 rows, then Return in the last cell five times
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T20
m() { "$H/m" "$@"; }
ONLY=" $* "
step() { n=$((n + 1)); (unset M_LOG; m move 790 590; sleep 0.4; m shot "T20-$name-$n" > /dev/null); }
variant() {
  local step; name=$1 n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  "$H/savedoc" "T20 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
made() { m key alt+shift+t; sleep 1.5; m dclick 368 331; m type "$1"; m key Tab; m type "$2"; m key Return; sleep 1.5; }
CONVERT='m key alt+a; sleep 0.3; step; m key alt+shift+t; sleep 1.5; step; m key Return; sleep 1.5; step'
D='m key alt+d; sleep 1'
mkdir -p "$OUT"
variant note 'm type one; m key alt+shift+n; sleep 1; m type Note' "$D" 'm key Tab; m type two; m key Return; m type three' "$CONVERT"
variant line 'm type one; m menu 139 9 160 203; sleep 1.5; m key Return; sleep 1; m type two; m key Return; m type three' "$CONVERT"
variant header 'm type one; m key alt+shift+h; sleep 1; m type Head' "$D" 'm type two; m key Return; m type three' "$CONVERT"
variant break 'm type one; m key alt+shift+b; sleep 1; m type two' "$CONVERT"
variant column 'm type one; m menu 139 9 160 251; sleep 1; m type two' "$CONVERT"
variant table 'm type above; m key Return; made 2 1; m type cell; m click 300 480; m type below' "$CONVERT"
AB='m click 300 480; m type a; m key Tab; m type b; sleep 0.3; m key alt+shift+Left; sleep 0.3'
TWO='step; m key alt+shift+t; sleep 1.5; m key Return; sleep 1.5; step'
variant tableabove 'made 2 1; m type cell' "$AB" "$TWO"
variant tabletwice "$AB" "$TWO" "$AB" "$TWO"
variant tablegone 'made 2 1; m type cell' "$AB" 'm key alt+shift+Up; m key BackSpace; sleep 0.5; m type a; m key Tab; m type b; m key alt+a' "$TWO"
NEW='m key alt+n; sleep 1.5'
AT='m type a; m key Tab; m type b; sleep 0.3; m key alt+a; sleep 0.3'
variant tablenew 'made 2 1; m type cell' "$NEW" "$AT" "$TWO"
variant tabletwicenew "$AT" "$TWO" "$NEW" "$AT" "$TWO"
variant tableundo 'made 2 1; m key alt+z; sleep 0.5' "$AT" "$TWO"
NINE='made 3 3; for c in A1 B1 C1 A2 B2 C2 A3 B3; do m type "$c"; m key Tab; done; m type C3; sleep 0.5; m drag 250 112 440 133; sleep 0.8; step'
SHARP='sleep 0.5; step; m type "#"; step'
variant chosenup "$NINE" "m key Up; $SHARP"
variant chosendown "$NINE" "m key Down; $SHARP"
variant chosentab "$NINE" "m key Tab; $SHARP"
variant chosenback "$NINE" "m key shift+Tab; $SHARP"
BEFORE='m type "alpha bravo"; m key Return; made 2 1; m type cell; sleep 0.5'
variant dragtable "$BEFORE" "m drag 90 72 500 74; $SHARP"
variant dragin "$BEFORE" "m drag 90 72 120 91; $SHARP"
variant dragcolumn 'm type "alpha bravo"; m menu 139 9 160 251; sleep 1; m type charlie; m key alt+Up; sleep 1' "m drag 90 152 500 154; $SHARP"
variant dragpage 'm type "alpha bravo"; m key alt+shift+b; sleep 1; m type charlie; m key alt+Up; sleep 1' "m drag 90 152 500 154; $SHARP"
variant keepafter "$BEFORE" 'm click 300 480; m type below; m key alt+shift+k; step'
variant keepnear "$BEFORE" 'm click 300 480; m type below; m click 300 72; m key alt+shift+k; step'
variant keepall "$BEFORE" 'm click 300 480; m type below; m key alt+a; m key alt+shift+k; step'
ROWS3='m type "alpha bravo"; m key Return; made 2 3; m type cell; m key Down Down Down; sleep 0.5; m type below; sleep 0.5'
variant dragdeep "$ROWS3" "m drag 90 72 120 133; $SHARP"
variant dragright "$ROWS3" "m drag 90 72 400 112; $SHARP"
variant dragup "$ROWS3" "m drag 90 152 120 133; $SHARP"
variant dragupdeep "$ROWS3" "m drag 90 152 120 91; $SHARP"
variant shiftin "$ROWS3" "m click 90 72; sleep 1; m sclick 120 112; $SHARP"
variant shiftup "$ROWS3" "m click 90 152; sleep 1; m sclick 120 112; $SHARP"
ROWS6='m type "alpha bravo"; m key Return; made 2 6; m type cell; m key Down Down Down Down Down Down; sleep 0.5; m type below; sleep 0.5'
variant dragbig "$ROWS6" "m drag 90 72 120 154; $SHARP"
variant bigup "$ROWS6" "m drag 90 215 120 133; $SHARP"
BEL='m click 90 152; sleep 1' ALP='m click 90 72; sleep 1'
variant keysup "$ROWS3" "$BEL" 'm key shift+Up; step' 'm key shift+Up; step' "m key shift+Up; $SHARP"
variant keysdown "$ROWS3" "$ALP" 'm key shift+Down; step' 'm key shift+Down; step' "m key shift+Down; $SHARP"
variant keyup1 "$ROWS3" "$BEL" "m key shift+Up; $SHARP"
variant keydown1 "$ROWS3" "$ALP" "m key shift+Down; $SHARP"
variant keyleft "$ROWS3" 'm click 60 152; sleep 1' "m key shift+Left; $SHARP"
variant keyright "$ROWS3" 'm click 300 72; sleep 1' "m key shift+Right; $SHARP"
variant upcopy "$ROWS3" 'm drag 90 152 120 133; sleep 0.5; m key alt+c' 'm click 300 480; sleep 1; m key alt+v; step'
variant upback "$ROWS3" 'm drag 90 152 120 133; sleep 0.5; m key BackSpace; step'
variant upbold "$ROWS3" 'm drag 90 152 120 133; sleep 0.5; m key alt+b; step'
for rows in 28 29 30 31 32 33; do variant rows$rows "made 2 $rows" step; done
variant rowsup 'made 2 30' 'm key Tab; step' 'm key Tab Tab; step' 'm key Tab Tab; step' 'm key Tab Tab; step'
variant rowsup29 'made 2 29' 'm key Tab; step' 'm key Tab Tab; step'
variant rowstool 'made 2 30' 'm click 471 115; sleep 1; step'
variant rowstext 'made 2 30; m key Right' 'm key Return; step' 'm key Return; step' 'm key Return; step' 'm key Return Return; step' 'm type end; step'
"$H/wn" stop > /dev/null
