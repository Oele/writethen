#!/bin/bash
# ES1: Custom ▸ Edit/Delete Style… (⇧⌘E), photographed step by step (each variant once) and
# saved (docs/ES1/<variant>.wn), the actions logged. The dialog's list (D1, ST1b): Body
# Style at y 173, then 16 apart (Footer 189, Footnote 205, Header 221, Table 237, a new
# style 253); Cancel at 223,352, Delete at 324,352, Edit… at 396,352.
#   delpara    "Alpha", Return, "Beta"; Alpha given a new style (⇧⌘Y, OK); ⇧⌘E, the new
#              style's row, Delete (shots ES1-delpara-1 to -4)
#   editbody   "Alpha bravo." with bravo bold; ⇧⌘E, Body Style's row, Edit…, Size ▸ 18, OK
#              (shots ES1-editbody-1 to -5)
#   editbase   "Alpha", Return, "Beta", Alpha in Header Style; Body Style edited to 18 point
#              as in editbody: does Header Style, based on Body Style, follow? (shots
#              ES1-editbase-1 and -2)
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ES1
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
shot() { sleep 0.8; m shot "ES1-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ES1-$name" > /dev/null
  "$H/savedoc" "ES1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
LIST='m key shift+alt+e; sleep 2'
EDIT='m click 396 352; sleep 2'
SIZE18='m menu 293 9 320 91'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant delpara 'm type Alpha' 'm key Return' 'm type Beta' 'm click 80 70' 'm key shift+alt+y; sleep 2' \
  'm key Return; sleep 1.5' 'm click 300 90' "$LIST" 'shot 1' 'm click 260 253' 'shot 2' \
  'm click 324 352' 'shot 3' 'm key Return' 'shot 4'
variant editbody "m type 'Alpha bravo.'" 'm dclick 125 70' 'm key alt+b' 'm click 300 70' "$LIST" \
  'm click 260 173' "$EDIT" 'shot 1' "$SIZE18" 'shot 2' 'm key Return' 'shot 3' 'm key Return' 'shot 4'
variant editbase 'm type Alpha' 'm key Return' 'm type Beta' 'm click 80 70' 'pstyle 219' \
  'm click 300 90' "$LIST" 'm click 260 173' "$EDIT" "$SIZE18" 'm key Return' 'shot 1' \
  'm key Return' 'shot 2'
"$H/wn" stop > /dev/null
