#!/bin/bash
# E4: Copy Ruler and Paste Ruler, Copy Font-Size-Style and Paste Font-Size-Style (Custom menu),
# and Change Case (Edit menu). Each variant types in a new document, uses the commands,
# photographs the Edit menu (shots/E4-<variant>-menu, for the Undo item's name) and saves as
# WriteNow (docs/E4/<variant>.wn). Give variant names as arguments to run only those.
#
#   copyruler   "Alpha" Return "Bravo"; the first paragraph centred with the ruler; Command-1
#               in it, a click in the second, Command-2
#   rulerundo   as copyruler, then Command-Z: the Edit menu after it is photographed too
#   copyfss     "Alpha bravo"; "bravo" made Times 18 bold; Command-3 on it; "Alpha"
#               double-clicked, Command-4
#   copyfssred, copyfssonred   as copyfss, "bravo" red as well; "Alpha" made red before Command-4
#   copyfssup, copyfssonup   the same with Superscript
#   fsscaret    "Alpha bravo"; "bravo" made Times 18 bold, Command-3; a click at the end of
#               the text, Command-4, "charlie" typed
#   upper lower capitalize   "alpha BRAVO charlie-delta o'neil 3d mcdonald" selected, Edit >
#               Change Case…, the button
# copyruler left the second paragraph left-aligned although the Edit menu offered "Undo Paste
# Ruler" (first run). Perhaps Copy Ruler makes the ruler active, so that the click in the second
# paragraph only made it inactive and Paste Ruler went to the first. So, with "#" typed at the
# end to show where the insertion point is:
#   ruler4      as copyruler, but two clicks in the second paragraph
#   ruler5      as copyruler, with the screen photographed after Command-1 (E4-ruler5-copied)
#               and after the click (E4-ruler5-clicked)
#   fsscaret2   as fsscaret, but the click goes before "Alpha", and "X" is typed after Command-4
# (ruler2 and ruler3, which right-aligned the first paragraph and dragged its left indent, ran
# into "Do you want to insert a header or footer at the beginning of the document?" and are
# left out.)
#
# Geneva 12 on line 1 (y 72): "Alpha" spans x 73-108, "bravo" 112-146. Ruler: the active
# ruler's centre button at 139,53 (F2). Change Case dialog: Capitalize Words 444,216,
# Lowercase 444,250, Uppercase (default) 444,282; its left frame at x 275, y 170-300.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E4
PY=${WRITETHEN_PYTHON:-python3}
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
look() { "$PY" "$H/look" "$@"; }
centre_first() { m click 90 72; sleep 0.3; m click 73 36; sleep 0.8; m click 139 53; sleep 0.5; m click 90 72; sleep 0.5; }
bravo_big() { m dclick 129 72; sleep 0.3; m menu 252 9 290 155; sleep 0.3; m menu 293 9 320 91; sleep 0.3; k alt+b; }
change_case() { # the button's x and y
  m type "alpha BRAVO charlie-delta o'neil 3d mcdonald"; sleep 0.3; k alt+a
  k shift+alt+w; look wait-dark 275 170 276 300 120 10
  sleep 0.3; m click "$1" "$2"; look wait-light 275 170 276 300 20 10
}

ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.3; done
  unset M_LOG
  m move 790 590; sleep 0.3; m hold 91 9 "E4-$name-menu" > /dev/null; sleep 0.5
  "$H/savedoc" "E4 $name" "$OUT/$name.wn" > /dev/null
  m closeany
  echo "$name done"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant copyruler 'm type Alpha' 'k Return' 'm type Bravo' centre_first 'k alt+1' 'm click 90 88' 'k alt+2'
variant rulerundo 'm type Alpha' 'k Return' 'm type Bravo' centre_first 'k alt+1' 'm click 90 88' 'k alt+2' \
  'm move 790 590' 'm hold 91 9 E4-rulerundo-before > /dev/null' 'k alt+z'
variant copyfss "m type 'Alpha bravo'" bravo_big 'k alt+3' 'm dclick 90 72' 'k alt+4'
variant copyfssred "m type 'Alpha bravo'" bravo_big 'm color 1 2' 'k alt+3' 'm dclick 90 72' 'k alt+4'
variant copyfssonred "m type 'Alpha bravo'" bravo_big 'k alt+3' 'm dclick 90 72' 'm color 1 2' 'k alt+4'
variant copyfssup "m type 'Alpha bravo'" bravo_big 'm menu 336 9 360 219' 'k alt+3' 'm dclick 90 72' 'k alt+4'
variant copyfssonup "m type 'Alpha bravo'" bravo_big 'k alt+3' 'm dclick 90 72' 'm menu 336 9 360 219' 'k alt+4'
variant fsscaret "m type 'Alpha bravo'" bravo_big 'k alt+3' 'm click 400 72' 'k alt+4' 'm type charlie'
variant ruler4 'm type Alpha' 'k Return' 'm type Bravo' centre_first 'k alt+1' 'm click 90 88' 'sleep 0.8' 'm click 90 88' 'k alt+2' 'm type "#"'
variant ruler5 'm type Alpha' 'k Return' 'm type Bravo' centre_first 'k alt+1' 'm move 790 590' \
  'm shot E4-ruler5-copied > /dev/null' 'm click 90 88' 'm move 790 590' 'm shot E4-ruler5-clicked > /dev/null' \
  'k alt+2' 'm type "#"'
variant fsscaret2 "m type 'Alpha bravo'" bravo_big 'k alt+3' 'm click 74 74' 'k alt+4' 'm type X'
variant upper 'change_case 444 282'
variant lower 'change_case 444 250'
variant capitalize 'change_case 444 216'
"$H/wn" stop > /dev/null
