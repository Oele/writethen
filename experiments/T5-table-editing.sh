#!/bin/bash
# T5: editing with a table in the text: deleting, cutting, copying and pasting it and its
# cells, moving through it with the arrows, Shift-clicks across cells, and Undo after the
# palette's tools. In a document that WriteThen makes and WriteNow opens (as T3e): "above", a
# 3 by 3 table of A1 to C3, "below". After a fresh boot; each variant logged
# (docs/T5/<v>.log), photographed after its steps (T5-<v>-steps) and after a click far below
# the text (T5-<v>), and saved (<v>.wn). On the screen "above" is at y 72, the cells at x 120,
# 300, 420 and y 91, 112, 133, "below" at y 152; the text starts at x 73.
#   In the text around the table:
#   bsafter    the insertion point before "below", Backspace
#   delbefore  the insertion point after "above", forward Delete
#   across     a drag from the middle of "above" to the middle of "below", "x" typed
#   all        Select All (Cmd-A) with the insertion point in "below", Backspace
#   cutpaste   a drag from before "above" to after "below", Cut, Paste, Paste
#   copypaste  the same drag, Copy, the insertion point after "below", Paste
#   right      the insertion point after "above", Right four times, "x" typed
#   down       the insertion point in "above", Down twice, "x" typed
#   left       the insertion point before "below", Left twice, "x" typed
#   In the cells:
#   cellbs     a drag from A1 to B2, Backspace
#   celltype   a drag from A1 to B2, "z" typed
#   cellcut    a drag from A1 to B2, Cut, a click after "below", Paste
#   cellcopy   a drag from A1 to B2, Copy, a click in C3, Paste
#   sclick     a click in A1, a Shift-click in B2
#   cellarrow  a click after "A1", Right, "x" typed, Down, "y" typed
#   After a tool on B2, the Edit menu photographed (T5-<v>-menu: what Undo names the step),
#   then Undo (Cmd-Z):
#   undoadd    tool 2 (rows added)    undocol    tool 3 (a column removed)
#   undorow    tool 4 (a row removed) undosplit  tool 5 (cut into rows)
#   undohalf   tool 6 (cut in half)   undofill   tool 8's dark red
#   undoinsert Insert Table, 2 by 2, after "below", the same way
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T5
SHARED=$LAB/shared/T5
SOURCES=$LAB/sources/T5
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T5:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  local log=$M_LOG; unset M_LOG
  m move 790 590; sleep 0.5; m shot "T5-$name-steps" > /dev/null
  M_LOG=$log m click 300 560; sleep 0.5
  m move 790 590; sleep 0.5; m shot "T5-$name" > /dev/null
  "$H/savedoc" "T5 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$SOURCES/table3.log"
"$HERE/target/release/examples/wnreplay" "$SOURCES/table3.log" "$SOURCES/table3"
AFTER_ABOVE='m click 300 72'
AFTER_BELOW='m click 300 152'
BEFORE_BELOW='m click 74 152'
FOUR='m drag 120 91 300 112'
B2='m click 300 112'
variant bsafter "$BEFORE_BELOW" 'm key BackSpace'
variant delbefore "$AFTER_ABOVE" 'm key Delete'
variant across 'm drag 88 72 88 152' 'm type x'
variant all "$AFTER_BELOW" 'm key alt+a' 'm key BackSpace'
variant cutpaste 'm drag 74 72 200 152' 'm key alt+x' 'm key alt+v' 'm key alt+v'
variant copypaste 'm drag 74 72 200 152' 'm key alt+c' "$AFTER_BELOW" 'm key alt+v'
variant right "$AFTER_ABOVE" 'm key Right Right Right Right' 'm type x'
variant down "$AFTER_ABOVE" 'm key Down Down' 'm type x'
variant left "$BEFORE_BELOW" 'm key Left Left' 'm type x'
variant cellbs "$FOUR" 'm key BackSpace'
variant celltype "$FOUR" 'm type z'
variant cellcut "$FOUR" 'm key alt+x' "$AFTER_BELOW" 'm key alt+v'
variant cellcopy "$FOUR" 'm key alt+c' 'm click 420 133' 'm key alt+v'
variant sclick 'm click 120 91' 'm sclick 300 112'
variant cellarrow 'm click 150 91' 'm key Right' 'm type x' 'm key Down' 'm type y'
MENU='m hold 97 9 "T5-$name-menu" > /dev/null'
UNDO='m key alt+z'
variant undoadd "$B2" 'm click 471 115' 'sleep 1' "$MENU" "$UNDO"
variant undocol "$B2" 'm click 471 141' 'sleep 1' "$MENU" "$UNDO"
variant undorow "$B2" 'm click 471 167' 'sleep 1' "$MENU" "$UNDO"
variant undosplit "$B2" 'm click 471 193' 'sleep 1' "$MENU" "$UNDO"
variant undohalf "$B2" 'm click 471 219' 'sleep 1' "$MENU" "$UNDO"
variant undofill "$B2" 'm pick 471 271 489 278' 'sleep 1' "$MENU" "$UNDO"
variant undoinsert "$AFTER_BELOW" 'm key alt+shift+t' 'sleep 1' 'm dclick 368 331' 'm type 2' \
  'm key Tab' 'm type 2' 'm key Return' 'sleep 2' "$MENU" "$UNDO"
"$H/wn" stop > /dev/null
