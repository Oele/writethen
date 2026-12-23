#!/bin/bash
# ES2: Custom ▸ Edit/Delete Style… (⇧⌘E), each variant once, in a new document, logged
# (docs/ES2/<variant>.log) and saved (<variant>.wn). ES1 found the flow: a click on a style's
# row selects it (Body Style at y 173, 16 apart); Delete (324,352) deletes it at once and
# closes the dialog; Edit… (396,352) opens the style's dialog, where the Font, Size and Style
# menus and the ruler change the style; its OK closes both dialogs.
#   del14       "Alpha" at 14 point and centred given a new style, which is then deleted:
#               does Alpha keep its look?
#   delchar     "Alpha bravo." with bravo 18 point bold given a new character style, which is
#               then deleted (the list photographed first: ES2-delchar-list). The list puts
#               the document's own character styles between two dotted lines, above the
#               footnote styles: Character Style-1's row is at y 269 (the first run clicked
#               the dotted line at 285, and stopped there)
#   editheader  "Alpha", Return, "Beta"; Alpha in Header Style; Header Style edited to 18 point
#   editlocal   "Alpha bravo." with bravo 14 point; Body Style edited to 18 point: does bravo
#               stay 14?
#   editfont    "Alpha bravo." with bravo bold; Body Style edited to Times
#   editruler   "Alpha", Return, "Beta"; Body Style edited with the ruler's centre button
#   cancel      "Alpha"; Body Style's dialog, Size ▸ 18, then Cancel (⌘.); then the list
#               dialog, if still open, photographed (ES2-cancel-after) and closed with ⌘.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ES2
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 0.8; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ES2-$name" > /dev/null
  "$H/savedoc" "ES2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
LIST='m key shift+alt+e; sleep 2'
EDIT='m click 396 352; sleep 2'
DELETE='m click 324 352; sleep 1.5'
OK='m key Return; sleep 1.5'
SIZE14='m menu 293 9 320 75'
SIZE18='m menu 293 9 320 91'
CENTRE='m click 73 36; sleep 0.8; m click 139 53; sleep 0.5'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant del14 'm type Alpha' "$SIZE14" 'm tclick 80 70' "$SIZE14" "$CENTRE" 'm click 400 300' 'm click 400 300' \
  'm key shift+alt+y; sleep 2' "$OK" "$LIST" 'm click 260 253' "$DELETE"
variant delchar "m type 'Alpha bravo.'" 'm dclick 125 70' 'm key alt+b' "$SIZE18" 'cstyle 139; sleep 1.5' "$OK" \
  "$LIST" 'sleep 0.5; m shot ES2-delchar-list > /dev/null' 'm click 260 269' "$DELETE"
variant editheader 'm type Alpha' 'm key Return' 'm type Beta' 'm click 80 70' 'pstyle 219' "$LIST" \
  'm click 260 221' "$EDIT" "$SIZE18" "$OK"
variant editlocal "m type 'Alpha bravo.'" 'm dclick 125 70' "$SIZE14" 'm click 300 70' "$LIST" \
  'm click 260 173' "$EDIT" "$SIZE18" "$OK"
variant editfont "m type 'Alpha bravo.'" 'm dclick 125 70' 'm key alt+b' 'm click 300 70' "$LIST" \
  'm click 260 173' "$EDIT" 'm menu 252 9 280 155' "$OK"
variant editruler 'm type Alpha' 'm key Return' 'm type Beta' "$LIST" 'm click 260 173' "$EDIT" \
  'm click 139 53' 'sleep 0.5; m shot ES2-editruler-dialog > /dev/null' "$OK"
variant cancel 'm type Alpha' "$LIST" 'm click 260 173' "$EDIT" "$SIZE18" 'm key alt+period; sleep 1.5' \
  'm shot ES2-cancel-after > /dev/null' 'm key alt+period; sleep 1.5'
"$H/wn" stop > /dev/null
