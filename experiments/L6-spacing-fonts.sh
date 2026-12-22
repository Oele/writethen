#!/bin/bash
# L6: where the baseline goes with other fonts and spacings, after L5 found that it depends on
# the font. As L5: a first paragraph "HHHH" in Geneva 12 with the new document's spacing marks
# where the text starts; the second paragraph, H's long enough to wrap, gets the variant's
# font, size and spacing. Saved as WriteNow to $WRITETHEN_LAB/docs/L6/<variant>.wn, screenshot
# L6-<variant>. Give variant names as arguments to run only those.
#
#   t12, t12s17, t12s24      Times 12 at 16, 17 and 24 points
#   h12s20 c12s20 p12s20 ny12s20 m9s20   Helvetica, Courier, Palatino, New York 12, Monaco 9 at 20
#   g14s24, g18s30, t24s40   Geneva 14 at 24, Geneva 18 at 30, Times 24 at 40
#   mixtg                    spacing 20; the first word in Times 12, the rest in Geneva 12
#   fx10 fx14 fx24 fx30      Geneva 12 at a fixed 10, 14, 24 and 30 points
#   fxt24                    Times 12 at a fixed 24 points
#
# Ruler and menus as in L5. Font menu (title x 252, items x 290): Courier y 43, Geneva 59,
# Helvetica 75, Monaco 91, New York 107, Palatino 123, Times 155. Size menu (title x 293,
# items x 320): 9 point y 27, 14 point 75, 18 point 91, 24 point 107.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L6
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
  m move 790 590; sleep 0.3; m shot "L6-$name" > /dev/null
  "$H/savedoc" "L6 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant t12 'font 155'
variant t12s17 'font 155' 'larger 1'
variant t12s24 'font 155' 'larger 8'
variant h12s20 'font 75' 'larger 4'
variant c12s20 'font 43' 'larger 4'
variant p12s20 'font 123' 'larger 4'
variant ny12s20 'font 107' 'larger 4'
variant m9s20 'font 91' 'size 27' 'larger 4'
variant g14s24 'size 75' 'larger 8'
variant g18s30 'size 91' 'larger 14'
variant t24s40 'font 155' 'size 107' 'larger 24'
variant mixtg 'larger 4' 'font 155' "m type 'HHHH '" 'font 59'
variant fx10 'smaller 6' 'fixed'
variant fx14 'smaller 2' 'fixed'
variant fx24 'larger 8' 'fixed'
variant fx30 'larger 14' 'fixed'
variant fxt24 'font 155' 'larger 8' 'fixed'
"$H/wn" stop > /dev/null
