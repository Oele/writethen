#!/bin/bash
# L5: where the baseline goes in lines with a line spacing other than 16 points. Each variant
# is a new document whose first paragraph, "HHHH" in Geneva 12 with the new document's spacing
# (lines of 16 pixels, baseline 12 below the top), marks where the text starts in the
# screenshot; the second paragraph, H's long enough to wrap, gets the variant's spacing, font
# and size. Saved as WriteNow to $WRITETHEN_LAB/docs/L5/<variant>.wn, screenshot L5-<variant>.
# Give variant names as arguments to run only those.
#
#   s14 ... s40   Geneva 12 with flexible spacing 14, 18 to 24, 30 and 40 points
#   g9s20         Geneva 9, spacing 20
#   t12s20        Times 12, spacing 20
#   g24s40        Geneva 24, spacing 40
#   fx12, fx20    Geneva 12, fixed spacing 12 and 20
#   fxg9          Geneva 9, fixed spacing 16
#
# Ruler: a click at (73, 36) activates it, then line spacing one point smaller at (356, 53),
# larger at (378, 53), Fixed/Flexible at (442, 53); a click at (400, 300) goes back into the
# text, at its end. Font menu (title x 252, items x 290): Geneva y 59, Times 155. Size menu
# (title x 293, items x 320): 9 point y 27, 24 point 107.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L5
m() { "$H/m" "$@"; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
size() { m menu 293 9 320 "$1"; sleep 0.3; }
times() { local n=$1 i; shift; for i in $(seq 1 "$n"); do "$@"; sleep 0.3; done; }
ruler() { m click 73 36; sleep 0.8; "$@"; sleep 0.5; m click 400 300; sleep 0.5; }
larger() { ruler times "$1" m click 378 53; }
smaller() { ruler times "$1" m click 356 53; }
fixed() { ruler m click 442 53; }
WORDS='HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH'

ONLY=" $* "
variant() { # name, then the commands that set up the second paragraph
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  m type 'HHHH'; m key Return; sleep 0.3
  for c in "$@"; do eval "$c"; sleep 0.2; done
  m type "$WORDS"; sleep 0.5
  m move 790 590; sleep 0.3; m shot "L5-$name" > /dev/null
  "$H/savedoc" "L5 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant s14 'smaller 2'
for n in 2 3 4 5 6 7 8 14 24; do variant "s$((16 + n))" "larger $n"; done
variant g9s20 'size 27' 'larger 4'
variant t12s20 'font 155' 'larger 4'
variant g24s40 'size 107' 'larger 24'
variant fx12 'smaller 4' 'fixed'
variant fx20 'larger 4' 'fixed'
variant fxg9 'size 27' 'fixed'
"$H/wn" stop > /dev/null
