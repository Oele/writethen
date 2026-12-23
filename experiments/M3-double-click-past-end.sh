#!/bin/bash
# M3: double and triple clicks beside the text (ST9 newchar: a double click right of a table
# cell's text left an insertion point at its end). Each variant in a new document, "Alpha
# bravo" typed (the line at y 64 to 79, "bravo" from x 112 to 146) with Return and "charlie"
# below it in some, or three lines of text; then the clicks, then "#" typed, which shows what
# was selected. Logged (docs/M3/<v>.log), photographed before the "#" (M3-<v>) and saved
# (<v>.wn).
#   past2 past4 past5 past6 past7 past8 past60   a double click at x 142, 144, 145, 146, 147,
#              148 and 200
#   mark4 mark8 mark60   at 144, 148 and 200 with a paragraph below it
#   wrap       a double click at x 600 on the first of three lines
#   left       a double click left of the text (x 40)
#   below      a double click far below the text, at x 100
#   belowone   one click there
#   triple     a triple click 60 pixels past "bravo", a paragraph below it
#   above      a double click between the header band and the text, at x 118
#   abovethree a triple click there
#   ruled      the same in the second of two paragraphs: leaving the ruler does not scroll
#              then (E1), so the triple click is below the text
#   word       a double click on "bravo", to check the place
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/M3
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  M_LOG= m move 790 590; sleep 0.4; M_LOG= m shot "M3-$name" > /dev/null
  m type '#'; sleep 0.4
  unset M_LOG
  "$H/savedoc" "M3 $name" "$OUT/$name.wn" > /dev/null
  m closeany
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
ONE='m type "Alpha bravo"'
TWO='m type "Alpha bravo"; m key Return; m type charlie'
THREE='for i in 1 2 3; do m type "the quick brown fox jumps over the lazy dog and runs "; done'
variant word "$ONE" 'm dclick 120 72'
variant past2 "$ONE" 'm dclick 142 72'
variant past4 "$ONE" 'm dclick 144 72'
variant past8 "$ONE" 'm dclick 148 72'
variant past60 "$ONE" 'm dclick 200 72'
variant mark4 "$TWO" 'm dclick 144 72'
variant mark8 "$TWO" 'm dclick 148 72'
variant mark60 "$TWO" 'm dclick 200 72'
variant wrap "$THREE" 'm dclick 600 72'
variant left "$TWO" 'm dclick 40 88'
variant below "$TWO" 'm dclick 100 300'
variant triple "$TWO" 'm tclick 200 72'
# Leaving the ruler scrolls to the top of the page (C1): the text at y 149 then.
variant above "$ONE" 'm click 300 30; sleep 0.4; m click 300 200' 'm dclick 118 136'
variant abovethree "$ONE" 'm click 300 30; sleep 0.4; m click 300 200' 'm tclick 118 136'
variant past5 "$ONE" 'm dclick 145 72'
variant past6 "$ONE" 'm dclick 146 72'
variant past7 "$ONE" 'm dclick 147 72'
variant belowone "$TWO" 'm click 100 300'
variant ruled "$TWO" 'm click 300 30; sleep 0.4; m click 300 200' 'm tclick 118 136'
"$H/wn" stop > /dev/null
