#!/bin/bash
# ST4c: Remove and Add to Style after a ruler change, with the ruler left first (ST4b found the
# Custom menu disabled while the ruler is active), and Character Styles ▸ Remove on text in no
# character style. Each variant once in a new document after a fresh boot, logged
# (docs/ST4c/<v>.log), photographed before the last command (ST4c-<v>-before) and after it
# (ST4c-<v>), and saved (<v>.wn). TEXT is "Alpha bravo charlie.", Return, "Delta echo.".
#   removeruler  TEXT, Select All, Header Style; a click in the first paragraph, the ruler
#                activated (73,36) and its right-alignment button (168,53); a click on the
#                first line (300,157: the window shows the page's top once the ruler is
#                active) leaves the ruler; Paragraph Styles ▸ Remove
#   addruler     the same, the first paragraph then triple-clicked; Add to Style (⇧⌘Z)
#   cremoveplain "Alpha bravo charlie.", bravo double-clicked, ⌘B; Character Styles ▸ Remove
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST4c
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
TEXT="m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo.'"
HEADERALL='m key alt+a; sleep 0.5; pstyle 219'
RIGHT='m click 73 36; sleep 0.8; m click 168 53; sleep 0.8'
ONLY=" $* "
variant() {
  local c last; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  last=${*: -1}
  for c in "${@:1:$#-1}"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.5; m shot "ST4c-$name-before" > /dev/null
  eval "$last"; sleep 1.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST4c-$name" > /dev/null
  "$H/savedoc" "ST4c $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant removeruler "$TEXT" "$HEADERALL" 'm click 80 70' "$RIGHT" 'm click 300 157' 'pstyle 139'
variant addruler "$TEXT" "$HEADERALL" 'm click 80 70' "$RIGHT" 'm click 300 157' 'm tclick 300 157' \
  'm key alt+shift+z'
variant cremoveplain "m type 'Alpha bravo charlie.'" 'm dclick 125 70' 'm key alt+b' 'cstyle 155'
"$H/wn" stop > /dev/null
