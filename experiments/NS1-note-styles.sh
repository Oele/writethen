#!/bin/bash
# NS1: does a new footnote go by the notes' styles as they are, and what does a header higher than the page do?
#
# In a new document "Alpha", then Custom ▸ Edit/Delete Style… (the rows as in ES2), then Insert New Footnote (⇧⌘N),
# "Note", back to the text (⌘D), and " bravo" behind the reference:
#   plain      no style edited
#   notesize   Footnote Style at 18 point
#   numsize    Footnote Number Style at 18 point
#   refsize    Footnote Reference Style at 18 point
#   bodyfont   Body Style, on which Footnote Style is based, in Times
#   bodyruler  Body Style centred with the ruler's button
#   second     plain first, then Footnote Style at 18 point and a second note behind " bravo"
#   secondnum  the same with Footnote Number Style
# And with "Alpha", Return, "Beta" in the text:
#   tallhead   a header of sixty lines "Head"
#   tallboth   the same, and a footer of sixty lines "Foot"
#   tallwide   tallhead, and then landscape paper in File ▸ Page Setup
#   widetall   the paper first
#   a4tall     tallhead on A4, chosen first
#   thirteen   a header of thirteen lines, 208 points, in place of its text
# Each after a fresh boot, photographed (NS1-<v>) and saved (docs/NS1/<v>.wn), the actions logged (<v>.log); the tall
# ones also in Print Preview (NS1-<v>-preview) and as PostScript (<v>.ps). Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/NS1
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
variant() {
  local step; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type Alpha; sleep 0.3
  for step in "$@"; do eval "$step"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "NS1-$name" > /dev/null
  "$H/savedoc" "NS1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  case $name in *tall*|thirteen)
    "$H/printps" "NS1 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: no PostScript"
    m key alt+shift+p; sleep 4; m shot "NS1-$name-preview" > /dev/null;;
  esac
  echo "$name done"
}
edit() { m key shift+alt+e; sleep 2; m click 260 "$1"; sleep 0.5; m click 396 352; sleep 2; }
OK='m key Return; sleep 1.5'
SIZE18='m menu 293 9 320 91'
NOTE="m key alt+shift+n; sleep 1.5; m type Note; m key alt+d; sleep 1.5; m type ' bravo'"
sixty() { local i; for i in $(seq 60); do m type "$1"; m key Return; done; sleep 1; }
variant plain "$NOTE"
variant notesize 'edit 205' "$SIZE18" "$OK" "$NOTE"
variant numsize 'edit 269' "$SIZE18" "$OK" "$NOTE"
variant refsize 'edit 285' "$SIZE18" "$OK" "$NOTE"
variant bodyfont 'edit 173' 'm menu 252 9 280 155' "$OK" "$NOTE"
variant bodyruler 'edit 173' 'm click 139 53' "$OK" "$NOTE"
variant second "$NOTE" 'edit 205' "$SIZE18" "$OK" "$NOTE"
variant secondnum "$NOTE" 'edit 269' "$SIZE18" "$OK" "$NOTE"
variant tallhead 'm key Return; m type Beta' 'm key alt+shift+h; sleep 1.5; sixty Head; m key alt+d; sleep 1.5'
variant tallboth 'm key Return; m type Beta' 'm key alt+shift+h; sleep 1.5; sixty Head; m key alt+d; sleep 1.5' \
  'm key alt+shift+f; sleep 1.5; sixty Foot; m key alt+d; sleep 1.5'
# The LaserWriter 8 Page Setup dialog (P17); an alert after it, that the column is narrower, has OK as its default.
page() { m key alt+shift+u; sleep 3; eval "$1"; sleep 0.5; m click 603 44; sleep 3; m key Return; sleep 1; }
HEADS='m key alt+shift+h; sleep 1.5; sixty Head; m key alt+d; sleep 1.5'
variant tallwide "$HEADS" 'page "m click 427 159"'
variant widetall 'page "m click 427 159"' "$HEADS"
variant a4tall 'page "m drag 385 65 385 99"' "$HEADS"
variant thirteen 'm key alt+shift+h; sleep 1.5; m key alt+a; for i in 1 2 3 4 5 6 7 8 9 10 11 12; do m type Head; m key Return; done; m type Head; m key alt+d; sleep 1.5'
"$H/wn" stop > /dev/null
