#!/bin/bash
# H2: the lines Format ▸ Insert Horizontal Line… makes. The dialog keeps its choices from one
# use to the next, and its pop-ups open with the current item under the mouse, so one item
# further is always 16 pixels down. Each variant after a fresh boot, logged (docs/H2/<v>.log),
# photographed (H2-<v>), saved (<v>.wn) and printed (<v>.ps):
#   lines        the 24 items of Line, one line each, below each other in one document
#   fills        the 9th item (the thickest solid line) with each Fill, 40 steps down the list
#   morefills    the same from the 41st Fill on, 40 steps further
#   mixed        a double and a triple line, each with the 2nd and the 6th Fill
#   mid          "Alphabravo", the insertion point after "Alpha", the line
#   selected     "Alpha bravo", "bravo" selected, the line
#   indent1      the first-line indent at 2", the line in an empty paragraph and after "Alpha"
#   cell         a table of 2 by 1, the line in its first cell
#   cells        a table of 3 by 1, a line in each of its cells
#   size24       24 points chosen, the line, "x"
#   header       the line in a header
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/H2
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "H2-$name" > /dev/null
  "$H/savedoc" "H2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/printps" "H2 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"
  echo "$name done"
}
mkdir -p "$OUT"
OPEN='m menu 139 9 170 203; sleep 1.2'
OK='m click 481 294; sleep 1'
LINE="$OPEN; $OK"
# line N, fill N: the item N places below the current one
line() { m pick 393 207 393 $((207 + 16 * $1)); sleep 0.6; }
fill() { m pick 393 234 393 $((234 + 16 * $1)); sleep 0.6; }
next_lines() { local i; for i in $(seq 1 "$1"); do eval "$OPEN"; line 1; eval "$OK"; done; }
next_fills() { local i; for i in $(seq 1 "$1"); do eval "$OPEN"; fill 1; eval "$OK"; done; }
variant lines "$OPEN; line -1; $OK" 'next_lines 23'
variant fills "$OPEN; line 7; $OK" 'next_fills 40'
variant morefills "$OPEN; line 7; for i in {1..40}; do fill 1; done; $OK" 'next_fills 40'
variant mixed "$OPEN; line 10; fill 1; $OK" "$OPEN; fill 4; $OK" "$OPEN; line 9; $OK" "$OPEN; fill -4; $OK"
variant mid 'm type Alphabravo' 'm key Left Left Left Left Left' "$LINE" 'm type x'
variant selected 'm type "Alpha bravo"' 'm key shift+Left shift+Left shift+Left shift+Left shift+Left' "$LINE"
variant indent1 'm click 73 36; sleep 0.8' 'm drag 73 41 145 41; sleep 0.8' 'm click 300 300' 'm key alt+Down' "$LINE" 'm type Alpha' "$LINE"
variant cell 'm key shift+alt+t; sleep 2; m type 2; m key Tab; m type 1; m key Return; sleep 2' 'm type Alpha' "$LINE" 'm type x'
variant cells 'm key shift+alt+t; sleep 2; m type 3; m key Tab; m type 1; m key Return; sleep 2' "$LINE" 'm key Tab' "$LINE" 'm key Tab' "$LINE" 'm type x'
variant size24 'm menu 293 9 320 107; sleep 0.8' "$LINE" 'm type x'
variant header 'm key alt+shift+h; sleep 2' 'm type Alpha' "$LINE" 'm type x'
"$H/wn" stop > /dev/null
