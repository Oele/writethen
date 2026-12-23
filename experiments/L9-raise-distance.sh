#!/bin/bash
# L9: how far Superscript and Subscript move text. The document records the distance with every
# run: L8 found 4 for Geneva 12, 8 for Geneva 24, 3 or 4 for Times 12, and G2 found 1 for text
# with a picture. Each case is on a page of its own. Per variant one document, after a fresh boot,
# logged (docs/L9/<v>.log), photographed (L9-<v>) and saved (<v>.wn):
#   typed      for the sizes 9, 10, 14, 18, 24, 36, 48, 60 and 72 of Geneva: the size, then
#              Superscript in the empty line, "A"
#   after      the same with "x" typed before Superscript
#   selected   the same, "Alpha" typed, selected and made Superscript
#   times, timesafter, timesselected   the same in Times
#   down       as selected, with Subscript
#   picture    "Alpha ", G1's picture, " bravo", and Superscript for: "bravo"; the picture;
#              "Alpha"; the picture and " bravo"
#   key        as selected, for 12 and 24 points, with the key Command-H instead of the menu
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L9
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "L9-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$SHARED"
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2; step inserted
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "L9-$name" > /dev/null
  "$H/savedoc" "L9 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
sup() { m menu 336 9 360 219; sleep 0.3; }
sub() { m menu 336 9 360 251; sleep 0.3; }
none() { m menu 336 9 360 235; sleep 0.3; }
page() { none; m key alt+shift+b; sleep 0.6; }
each() { local y; for y in 27 43 75 91 107 123 139 155 171; do m menu 293 9 320 $y; sleep 0.3; "$@"; page; done; }
typed() { sup; m type A; }
after() { m type x; sup; m type A; }
word() { m type Alpha; m key shift+Left shift+Left shift+Left shift+Left shift+Left; "$1"; m key Right; }
raise() { m key alt+h; sleep 0.3; }
box() { m type "Alpha "; insert box; m type " bravo"; }
back() { local i; for i in $(seq "$1"); do m key "$2"; done; }
TIMES='m menu 252 9 290 155; sleep 0.3'
variant typed 'each typed'
variant after 'each after'
variant selected 'each word sup'
variant times "$TIMES" 'each typed'
variant timesafter "$TIMES" 'each after'
variant timesselected "$TIMES" 'each word sup'
variant down 'each word sub'
variant picture 'box; back 5 shift+Left; sup; m key Right; page' \
  'box; back 6 Left; back 1 shift+Left; sup; m key Right; m key alt+Down; page' \
  'box; back 8 Left; back 5 shift+Left; sup; m key Right; m key alt+Down; page' \
  'box; back 7 shift+Left; sup; m key Right'
variant key 'word raise; page' 'm menu 293 9 320 107; word raise; page'
"$H/wn" stop > /dev/null
