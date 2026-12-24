#!/bin/bash
# E3: the Font, Size and Style menus. Each variant types in a new document, chooses menu items
# with a selection or at the insertion point, photographs the Edit menu (shots/E3-<variant>-
# menu, for the name of the Undo item) and saves the document as WriteNow
# (docs/E3/<variant>.wn), whose runs show the formats. Give variant names as arguments to run
# only those.
#
# On a selection ("bravo" double-clicked in "Alpha bravo charlie."):
#   fontsel     Font > Times
#   sizesel     Size > 18 Point
#   larger      Size > Larger (Command-K)
#   larger3     Command-K three times
#   smaller     Size > Smaller (Command-J)
#   smaller9    Size > 9 Point, then Command-J: is there a size below 9?
#   outline shadow condense extend strike   the Style menu item
#   outline2    Style > Outline twice
#   dunder      Style > Underline > Double
#   dotted      Style > Underline > Dotted
#   red         Style > Color, the swatch in row 1, column 2 (a red)
#   plain       "bravo" in Times 18, bold, red; Select All, Command-T (Plain Text)
#   largermixed "bravo" in 18 point; Select All, Command-K
#   dunder2     Style > Underline > Double twice
#   smallest    Size > 9 Point, then Command-J ten times
#   mixbold     "Alpha " plain and "bravo" bold, Select All, Command-B; mixboldback: "Alpha " the bold one
#   mixunder, mixunderback   the same with Command-U
#   plainup     Strike Thru and Superscript, then Select All and Command-T
# At the insertion point ("Alpha " typed, the item chosen, "bravo" typed):
#   fontcaret sizecaret largercaret colorcaret
# The palette:
#   palette     for each of the 88 swatches, row by row, the swatch chosen and "x" typed: the
#               document holds every swatch's colour
#
# Geneva 12 on line 1 (y 72): "bravo" spans x 112-146. Menu titles: Font 252, Size 293, Style
# 336; items 16 pixels apart from y 27 (Font: Times 155; Size: 9 Point 27 … 72 Point 171).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E3
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
font() { m menu 252 9 290 "$1"; sleep 0.3; }      # Font menu item at row y
size() { m menu 293 9 320 "$1"; sleep 0.3; }      # Size menu item at row y
style() { m menu 336 9 380 "$1"; sleep 0.3; }     # Style menu item at row y
under() { m submenu 336 9 380 75 460 "$1"; sleep 0.3; }
bravo() { m dclick 129 72; sleep 0.3; }
start() { m type 'Alpha bravo charlie.'; sleep 0.3; bravo; }

ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.3; done
  unset M_LOG
  m move 790 590; sleep 0.3; m hold 91 9 "E3-$name-menu" > /dev/null; sleep 0.5
  "$H/savedoc" "E3 $name" "$OUT/$name.wn" > /dev/null
  m closeany
  echo "$name done"
}

palette() {
  local r c
  for r in $(seq 0 10); do for c in $(seq 0 7); do m color "$r" "$c"; sleep 0.2; m type x; done; done
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close

variant fontsel start 'font 155'
variant sizesel start 'size 91'
variant larger start 'k alt+k'
variant larger3 start 'k alt+k alt+k alt+k'
variant smaller start 'k alt+j'
variant smaller9 start 'size 27' 'k alt+j'
variant outline start 'style 91'
variant shadow start 'style 107'
variant condense start 'style 123'
variant extend start 'style 139'
variant strike start 'style 155'
variant outline2 start 'style 91' 'style 91'
variant dunder start 'under 91'
variant dotted start 'under 171'
variant red start 'm color 1 2'
variant plain start 'font 155' 'size 91' 'k alt+b' 'm color 1 2' 'k alt+a alt+t'
variant largermixed start 'size 91' 'k alt+a alt+k'
variant fontcaret "m type 'Alpha '" 'font 155' 'm type bravo'
variant sizecaret "m type 'Alpha '" 'size 91' 'm type bravo'
variant largercaret "m type 'Alpha '" 'k alt+k' 'm type bravo'
variant colorcaret "m type 'Alpha '" 'm color 1 2' 'm type bravo'
variant palette palette
variant dunder2 start 'under 91' 'under 91'
variant smallest start 'size 27' 'k alt+j alt+j alt+j alt+j alt+j alt+j alt+j alt+j alt+j alt+j'
variant mixbold "m type 'Alpha '" 'k alt+b' 'm type bravo' 'k alt+a alt+b'
variant mixboldback 'k alt+b' "m type 'Alpha '" 'k alt+b' 'm type bravo' 'k alt+a alt+b'
variant mixunder "m type 'Alpha '" 'k alt+u' 'm type bravo' 'k alt+a alt+u'
variant plainup start 'style 155' 'm menu 336 9 360 219' 'k alt+a alt+t'
variant mixunderback 'k alt+u' "m type 'Alpha '" 'k alt+u' 'm type bravo' 'k alt+a alt+u'
"$H/wn" stop > /dev/null
