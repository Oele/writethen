#!/bin/bash
# L4: how tall lines are and where their baselines go. Each variant is a new document with a
# paragraph of capital H's long enough to wrap, then a second paragraph "HHHH", in the
# variant's font, size, style or line spacing. H has no descender, so in the screenshot the
# last row of each line's ink is the row above its baseline; the document's index records the
# height of the text. Saved as WriteNow and "Text with line breaks" to
# $WRITETHEN_LAB/docs/L4/<variant>.{wn,txt}, screenshot L4-<variant>. Give variant names as
# arguments to run only those.
#
# Menus: Font title x 252, items at x 290: Chicago y 27, Courier 43, Geneva 59, Helvetica 75,
# New York 107, Palatino 123, Symbol 139, Times 155. Size title x 293, items at x 320: 12 point
# y 59, 24 point 107; other sizes through Shift-Cmd-O. Ruler: a click at (73, 36) activates it,
# then line spacing one point smaller at (356, 53), larger at (378, 53), Fixed/Flexible at
# (442, 53); a click at (400, 300) goes back into the text. Cmd-H superscript, Cmd-L
# subscript; Style menu (title x 336, items x 360) Plain Text at y 235 ends them.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L4
m() { "$H/m" "$@"; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }
size() { m menu 293 9 320 "$1"; sleep 0.3; }
style() { m menu 336 9 360 "$1"; sleep 0.3; }
other_size() { m key alt+shift+o; sleep 1.2; m type "$1"; sleep 0.3; m key Return; sleep 0.8; }
times() { local n=$1 i; shift; for i in $(seq 1 "$n"); do "$@"; sleep 0.3; done; }

WORDS='HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH HHHH'
text() { m type "$WORDS"; m key Return; m type 'HHHH'; }

ONLY=" $* "
variant() { # name, then the commands that set up the document, then text (or own typing)
  local name=$1 c; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  for c in "$@"; do eval "$c"; sleep 0.2; done
  sleep 0.5; m move 790 590; sleep 0.3; m shot "L4-$name" > /dev/null
  "$H/savedoc" "L4 $name" "$OUT/$name.wn" > /dev/null
  "$H/savedoc" "L4 $name t" "$OUT/$name.txt" textlb > /dev/null
  m close
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close   # the untitled document WriteNow opens with: every variant starts from no window

variant geneva12 text
variant geneva24 'size 107' text
variant times24 'font 155' 'size 107' text
variant palatino24 'font 123' 'size 107' text
variant newyork24 'font 107' 'size 107' text
variant courier24 'font 43' 'size 107' text
variant helvetica24 'font 75' 'size 107' text
variant symbol24 'font 139' 'size 107' text
variant chicago12 'font 27' text
variant geneva30 'other_size 30' text
variant times36 'font 155' 'other_size 36' text
variant times30 'font 155' 'other_size 30' text
variant palatino30 'font 123' 'other_size 30' text
variant helvetica30 'font 75' 'other_size 30' text
variant geneva26 'other_size 26' text
variant mixed "m type 'HHHH '" 'size 107' "m type H" 'size 59' "m type ' $WORDS'" 'm key Return' "m type HHHH"
ruler() { m click 73 36; sleep 0.8; "$@"; sleep 0.3; m click 400 300; sleep 0.5; }
variant larger4 'ruler times 4 m click 378 53' text
variant larger8 'ruler times 8 m click 378 53' text
variant smaller4 'ruler times 4 m click 356 53' text
variant smaller8 'ruler times 8 m click 356 53' text
variant fixed24 'ruler m click 442 53' 'size 107' text
variant larger8g24 'ruler times 8 m click 378 53' 'size 107' text
variant super "m type 'HHHH '" 'm key alt+h' "m type H" 'style 235' "m type ' $WORDS'" 'm key Return' "m type HHHH"
variant sub "m type 'HHHH '" 'm key alt+l' "m type H" 'style 235' "m type ' $WORDS'" 'm key Return' "m type HHHH"
variant outline12 'style 91' text
variant shadow12 'style 107' text
"$H/wn" stop > /dev/null
