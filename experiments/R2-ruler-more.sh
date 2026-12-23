#!/bin/bash
# R2: what the ruler does beyond R1 and F2: Undo, where a dragged marker or tab stops, tabs that
# meet, the line-spacing buttons and value, and markers dragged past each other.
#
# Each variant starts from a fresh boot in a new document of three paragraphs, "Alpha", "Bravo"
# and "Charlie", with the insertion point in the last one. Log, document and screenshots
# (R2-<variant>.png at the end, R2-<variant>-<step>.png on the way) as in the other
# experiments. Give variant names as arguments to run only those.
#
# Ruler coordinates as in F2: x = 1 + 72 * inches; the markers at y 36, the first-line mark at
# y 41, the buttons of the active ruler at y 53.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/R2
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.4; m shot "R2-$name-$1" > /dev/null; }

ONLY=" $* "
variant() { # name, then the steps
  name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; sleep 0.5
  m click 73 36; sleep 0.8               # activates the ruler
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  unset M_LOG
  step end
  m click 400 300; sleep 0.5             # back into the text
  m move 790 590; sleep 0.4; m shot "R2-$name" > /dev/null
  "$H/savedoc" "R2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
MENU='m hold 90 9 "R2-$name-menu" > /dev/null'
variant undo 'm click 168 53' "$MENU" 'm key alt+z' step\ undone "$MENU" 'm key alt+z'
variant undotwo 'm click 168 53' 'm click 356 53' 'm key alt+z'
variant undotab 'm drag 227 53 217 36' "$MENU" 'm key alt+z'
variant undoleft 'm drag 73 36 109 36' "$MENU" 'm key alt+z'
variant snap 'm drag 73 36 112 36' 'm drag 541 36 500 36'
variant snapoption 'm drag 73 36 112 36 super' 'm drag 541 36 500 36 super'
variant tabmove 'm drag 109 36 183 36'
variant tabmoveoption 'm drag 109 36 183 36 super'
variant tabonto 'm drag 109 36 145 36'
variant tabnewonto 'm drag 278 53 145 36'
variant tabpast 'm drag 227 53 580 36'
variant leftpast 'm drag 73 36 560 36'
variant rightpast 'm drag 541 36 40 36'
variant leftzero 'm drag 73 36 1 36'
variant firstleft 'm drag 73 41 37 41'
variant morespace 'm click 378 53' 'm click 378 53' 'm click 378 53'
variant lessspace 'm click 356 53' 'm click 356 53' 'm click 356 53'
variant value 'm click 405 53' step\ clicked 'm type 30' 'm key Return'
variant valuedouble 'm dclick 405 53' step\ clicked 'm type 30' 'm key Return'
variant typing 'm click 168 53' 'm type x' step\ typed
variant tabsetall 'm key alt+a' step\ all 'm drag 251 53 217 36'
variant paste 'm click 168 53' 'm click 100 72' 'm key alt+2' 'm click 100 104' 'm key alt+1' 'm click 100 72' 'm key alt+2' "$MENU"
"$H/wn" stop > /dev/null
