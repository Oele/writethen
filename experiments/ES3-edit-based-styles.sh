#!/bin/bash
# ES3: editing styles based on Body Style (ES2 editheader: Header Style given Size ▸ 18 in its
# dialog stayed 12 point). Each variant once, in a new document, logged (docs/ES3/<v>.log),
# photographed at each step (ES3-<v>-1: the dialog, -2: after the change, -3: after OK) and
# saved:
#   hsize      "Alpha" in Header Style; Header Style's dialog, Size ▸ 18, OK
#   hright     the same with the ruler's right-alignment button (158..178, 45..60)
#   tsize      "Alpha" in Table Style; Table Style's dialog (row y 237), Size ▸ 18, OK
#   hsizetwice "Alpha" in Header Style; Size ▸ 18 chosen twice in the dialog, OK
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ES3
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
shot() { sleep 0.8; m shot "ES3-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ES3-$name" > /dev/null
  "$H/savedoc" "ES3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
LIST='m key shift+alt+e; sleep 2'
EDIT='m click 396 352; sleep 2'
OK='m key Return; sleep 1.5'
SIZE18='m menu 293 9 320 91'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant hsize 'm type Alpha' 'pstyle 219' "$LIST" 'm click 260 221' "$EDIT" 'shot 1' "$SIZE18" 'shot 2' "$OK" 'shot 3'
variant hright 'm type Alpha' 'pstyle 219' "$LIST" 'm click 260 221' "$EDIT" 'shot 1' 'm click 168 53' 'shot 2' \
  "$OK" 'shot 3'
variant tsize 'm type Alpha' 'pstyle 235' "$LIST" 'm click 260 237' "$EDIT" 'shot 1' "$SIZE18" 'shot 2' "$OK" 'shot 3'
variant hsizetwice 'm type Alpha' 'pstyle 219' "$LIST" 'm click 260 221' "$EDIT" "$SIZE18" "$SIZE18" 'shot 2' \
  "$OK" 'shot 3'
"$H/wn" stop > /dev/null
