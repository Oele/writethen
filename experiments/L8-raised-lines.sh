#!/bin/bash
# L8: how tall lines are whose text is all raised or lowered, with and without pictures. Each
# case is a paragraph on a page of its own, so that the document records its height apart.
# Per variant one document, after a fresh boot, logged (docs/L8/<v>.log), photographed (L8-<v>)
# and saved (<v>.wn):
#   geneva     Geneva 12: "Alpha" superscript; subscript; "Al" superscript, "pha" normal; "Al"
#              subscript, "pha" normal; "Al" normal, "pha" superscript; "Al" normal, "pha"
#              subscript
#   geneva24, times, times24   the same in Geneva 24 and Times 12 and 24
#   spaced     the first two with the line spacing 30
#   tight      the first two with the line spacing 10
#   picture    G1's picture of 100 by 60: superscript; subscript; normal, then "x" in
#              superscript; normal, then "x" in subscript; superscript, then "x" normal
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L8
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "L8-$name-$1" > /dev/null; }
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
  m move 790 590; sleep 0.5; m shot "L8-$name" > /dev/null
  "$H/savedoc" "L8 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
sup() { m menu 336 9 360 219; sleep 0.3; }
sub() { m menu 336 9 360 251; sleep 0.3; }
none() { m menu 336 9 360 235; sleep 0.3; }
page() { none; m key alt+shift+b; sleep 0.6; }
six() { sup; m type Alpha; page; sub; m type Alpha; page; sup; m type Al; none; m type pha; page
  sub; m type Al; none; m type pha; page; m type Al; sup; m type pha; page; m type Al; sub; m type pha; }
spacing() { m click 73 36; sleep 0.8; m click 405 53; sleep 1; m type "$1"; m key Return; sleep 0.6; m click 300 300; m key alt+Down; }
variant geneva six
variant geneva24 'm menu 293 9 320 107' six
variant times 'm menu 252 9 290 155' six
variant times24 'm menu 252 9 290 155' 'm menu 293 9 320 107' six
variant spaced 'spacing 30' 'sup; m type Alpha; page; sub; m type Alpha'
variant tight 'spacing 10' 'sup; m type Alpha; page; sub; m type Alpha'
variant picture 'sup; insert box; page' 'sub; insert box; page' 'insert box; sup; m type x; page' \
  'insert box; sub; m type x; page' 'sup; insert box; none; m type x'
"$H/wn" stop > /dev/null
