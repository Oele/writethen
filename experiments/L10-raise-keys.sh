#!/bin/bash
# L10: Superscript and Subscript by their keys, and once more by the menu. L9 found that the menu
# moves text by 3/8 of the font's ascent and Command-H by a single point. Each case is on a page of
# its own. Per variant one document, after a fresh boot, logged (docs/L10/<v>.log), photographed
# (L10-<v>) and saved (<v>.wn):
#   keys       "Alpha" selected and given in turn: H; H H; H H H; L; L L; H L; H L L (H and L with
#              Command)
#   mixed      the same with: the menu's Superscript and H; Superscript and L; Subscript and H;
#              Superscript twice; Superscript and Subscript; H and Superscript; H and None
#   twoparts   "Alpha", its last three letters made Superscript, all of it selected, H; the same, L;
#              the same, Superscript; the same, Subscript
#   typing     H in the empty line, then "A"; H twice, "A"; L, "A"; "x", H, "A"
#   times12    Times: Superscript, "A", on three pages; "x", Superscript, "A", on three; "Alpha"
#              selected and made Superscript, on two
#   times12b   the same after one Command-Down first
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/L10
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "L10-$name" > /dev/null
  "$H/savedoc" "L10 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
sup() { m menu 336 9 360 219; sleep 0.3; }
sub() { m menu 336 9 360 251; sleep 0.3; }
none() { m menu 336 9 360 235; sleep 0.3; }
page() { none; m key alt+shift+b; sleep 0.6; }
all() { m key shift+Left shift+Left shift+Left shift+Left shift+Left; }
word() { local c; m type Alpha; all; for c in "$@"; do "$c"; done; m key Right; page; }
up() { m key alt+h; sleep 0.3; }
down() { m key alt+l; sleep 0.3; }
parts() { m type Alpha; m key shift+Left shift+Left shift+Left; sup; m key Right; all; "$1"; m key Right; page; }
type_after() { local c; for c in "$@"; do "$c"; done; m type A; page; }
x_after() { m type x; sup; m type A; page; }
TIMES='m menu 252 9 290 155; sleep 0.3'
TWELVE='type_after sup; type_after sup; type_after sup; x_after; x_after; x_after; word sup; word sup'
variant keys 'word up; word up up; word up up up; word down; word down down; word up down; word up down down'
variant mixed 'word sup up; word sup down; word sub up; word sup sup; word sup sub; word up sup; word up none'
variant twoparts 'parts up; parts down; parts sup; parts sub'
variant typing 'type_after up; type_after up up; type_after down; m type x; type_after up'
variant times12 "$TIMES" "$TWELVE"
variant times12b "$TIMES" 'm key alt+Down' "$TWELVE"
"$H/wn" stop > /dev/null
