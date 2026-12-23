#!/bin/bash
# ES4: the Affects check boxes of a style based on another (ES3: Header Style's dialog has
# them; only Alignment is checked, and the menus change only what is checked). Each variant
# once, in a new document: "Alpha" in Header Style, Edit/Delete Style…, Header Style's row,
# Edit…, a click on one box, OK; logged (docs/ES4/<v>.log) and saved, so that the style
# sheet shows which mask bit each box is. The boxes, on the 800 by 600 screen: Font, Size,
# Style, Color, Super/Sub at x 238 and y 298, 314, 330, 346, 362; Left Margin, First Line
# Indent, Right Margin, Alignment, Line Spacing, Tabs at x 334 and y 298 to 378.
#   font size style color super left first right align spacing tabs   one box each
#   size18     the Size box, then Size ▸ 18, OK: does Header Style become 18 point?
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ES4
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type Alpha; sleep 0.5; pstyle 219; m key shift+alt+e; sleep 2; m click 260 221; sleep 0.5
  m click 396 352; sleep 2
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m key Return; sleep 1.5
  unset M_LOG
  "$H/savedoc" "ES4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m closeany > /dev/null 2>&1 || true
  echo "$name done"
}
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
y=298
for b in font size style color super; do variant $b "m click 238 $y"; y=$((y + 16)); done
y=298
for b in left first right align spacing tabs; do variant $b "m click 334 $y"; y=$((y + 16)); done
variant size18 'm click 238 314' 'm menu 293 9 320 91'
"$H/wn" stop > /dev/null
