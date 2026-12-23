#!/bin/bash
# CS1: character styles (Custom ▸ Character Styles), each variant once, in a new document,
# logged (docs/CS1/<variant>.log) and saved (<variant>.wn). The submenu opens beside its
# item (y 139): New… at 139, Remove at 155, then "No Character Style" at 187 and the
# document's own character styles from 203, 16 apart (cmenu, cnew; the two footnote styles
# are not listed).
#   cmenu      the submenu held open in a new document (shot CS1-cmenu-sub), nothing saved
#   cnew       "Alpha bravo charlie.", bravo double-clicked, ⌘B, Size ▸ 18, Character Styles ▸
#              New…, Return (OK, the name Character Style-1); the submenu held open (shot
#              CS1-cnew-sub)
#   capply     as cnew, then charlie double-clicked and Character Styles ▸ Character Style-1;
#              then a click inside charlie (the pop-ups' shot)
#   cnone      as cnew, then bravo double-clicked and No Character Style
#   ctype      as cnew, then bravo double-clicked, → (the insertion point after it), "X"
#   cthenpara  as cnew, then a click in the paragraph and Paragraph Styles ▸ Header Style:
#              does the character style stay?
# First run (cmenu, cnew, and capply and cfootref with the wrong items) once; this is the
# second.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/CS1
m() { "$H/m" "$@"; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 0.8; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 0.8; }
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
variant() {
  local c; name=$1; shift
  wanted "$name" || return 0
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "CS1-$name" > /dev/null
  "$H/savedoc" "CS1 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
TEXT="m type 'Alpha bravo charlie.'"
BOLD18='m dclick 125 70; m key alt+b; sleep 0.5; m menu 293 9 320 91'
NEW='cstyle 139; sleep 1.5; m key Return; sleep 1.5'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
if wanted cmenu; then
  m new; m hold 200 9 CS1-cmenu-sub 240 139 > /dev/null; sleep 0.5; m close; echo "cmenu shot"
fi
variant cnew "$TEXT" "$BOLD18" "$NEW" 'm hold 200 9 CS1-cnew-sub 240 139 > /dev/null'
variant capply "$TEXT" "$BOLD18" "$NEW" 'm dclick 190 70' 'cstyle 203' 'm click 195 70'
variant cnone "$TEXT" "$BOLD18" "$NEW" 'm dclick 125 70' 'cstyle 187'
variant ctype "$TEXT" "$BOLD18" "$NEW" 'm dclick 125 70' 'm key Right' 'm type X'
variant cthenpara "$TEXT" "$BOLD18" "$NEW" 'm click 80 70' 'pstyle 219'
"$H/wn" stop > /dev/null
