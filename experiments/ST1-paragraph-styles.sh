#!/bin/bash
# ST1: paragraph styles (Custom ▸ Paragraph Styles), with the actions logged for the core's
# replay tests (docs/ST1/<variant>.log) and each document saved (<variant>.wn). In a new
# document each time:
#   pheader    "Alpha bravo.", Paragraph Styles ▸ Header Style
#   pfootnote  "Alpha bravo.", Paragraph Styles ▸ Footnote Style
#   ptable     "Alpha bravo.", Paragraph Styles ▸ Table Style
#   pbody      "Alpha bravo.", Header Style, then Body Style
#   pnew       Size ▸ 14, "Alpha", Paragraph Styles ▸ New… (⇧⌘Y), Return (OK, the name
#              Paragraph Style-1; OK leaves the paragraph's text selected, ST1b), a click
#              right of Alpha, Return, "Beta"
#   papply     "Alpha", Return, "Beta"; a triple click on Alpha, Size ▸ 14, ⇧⌘Y, Return; a
#              click in Beta's line, Paragraph Styles ▸ Paragraph Style-1 (listed last, ST1b)
#   pnewcenter "Alpha", the ruler's centre button (a click on the ruler to activate it, the
#              button, two clicks below the text to leave the ruler and put the insertion
#              point at the end), ⇧⌘Y, Return, a click right of Alpha, Return, "Beta"
#   plain      "Alpha" in a new document, after the others: are the style pop-ups shown?
# The Paragraph Styles submenu: New… at y 123, Body Style 171, Footer 187, Footnote 203,
# Header 219, Table 235, then a new style at 251 (ST1b).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST1
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST1-$name" > /dev/null
  "$H/savedoc" "ST1 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
NEW='m key shift+alt+y; sleep 2'
OK='m key Return; sleep 1.5'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant pheader "m type 'Alpha bravo.'" 'pstyle 219'
variant pfootnote "m type 'Alpha bravo.'" 'pstyle 203'
variant ptable "m type 'Alpha bravo.'" 'pstyle 235'
variant pbody "m type 'Alpha bravo.'" 'pstyle 219' 'pstyle 171'
variant pnew 'm menu 293 9 320 75' 'm type Alpha' "$NEW" "$OK" 'm click 300 70' 'm key Return' \
  'm type Beta'
variant papply 'm type Alpha' 'm key Return' 'm type Beta' 'm tclick 80 70' 'm menu 293 9 320 75' \
  "$NEW" "$OK" 'm click 100 90' 'pstyle 251'
variant pnewcenter 'm type Alpha' 'm click 73 36' 'm click 139 53' 'm click 400 300' 'm click 400 300' \
  "$NEW" "$OK" 'm click 300 70' 'm key Return' 'm type Beta'
variant plain 'm type Alpha'
"$H/wn" stop > /dev/null
