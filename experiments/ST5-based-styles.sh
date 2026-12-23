#!/bin/bash
# ST5: new styles based on another (the dialogs' Base this style on). Each variant once in a
# new document after a fresh boot, logged (docs/ST5/<v>.log), the dialog photographed after the
# base is chosen (ST5-<v>-dialog) and before OK (ST5-<v>-defined), the window after its last
# step (ST5-<v>), and saved (<v>.wn). TEXT is "Alpha bravo charlie.", Return, "Delta echo.".
#   pbody     "Alpha"; Paragraph Styles ▸ New…, Base this style on: Body Style, Size ▸ 18, OK
#   pheader   "Alpha"; New…, Base: Header Style, OK
#   pfollow   TEXT; the first paragraph clicked; New…, Base: Body Style, Size ▸ 18, OK; the
#             second paragraph (in Body Style) triple-clicked, ⌘B, Add to Style: does the new
#             style, based on Body Style, become bold?
#   cbase     "Alpha bravo charlie.", bravo bold 18 point made Character Style-1 (CS1);
#             charlie double-clicked; Character Styles ▸ New…, Base: Character Style-1, Style ▸
#             Italic, OK
# The Paragraph Style dialog's Base pop-up is at 383,272 (ST4a: None, a line, Body 304, Footer
# 320, Footnote 336, Header 352, Table 368); the Character Style dialog's at 347,251 (None, a
# line, then the document's character styles from 283, taken to be so).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST5
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
shot() { m move 790 590; sleep 0.5; m shot "ST5-$name-$1" > /dev/null; }
TEXT="m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo.'"
CNEW='m dclick 125 70; m key alt+b; sleep 0.5; size 91; cstyle 139; sleep 1; m key Return; sleep 1.5'
OK='m key Return; sleep 1.5'
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  shot after; m shot "ST5-$name" > /dev/null
  "$H/savedoc" "ST5 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant pbody 'm type Alpha' 'pstyle 123' 'm pick 383 272 383 304' 'shot dialog' 'size 91' 'shot defined' "$OK"
variant pheader 'm type Alpha' 'pstyle 123' 'm pick 383 272 383 352' 'shot dialog' "$OK"
variant pfollow "$TEXT" 'm click 80 70' 'pstyle 123' 'm pick 383 272 383 304' 'size 91' 'shot defined' "$OK" \
  'm tclick 80 96' 'm key alt+b' 'm key alt+shift+z'
variant cbase "m type 'Alpha bravo charlie.'" "$CNEW" 'm dclick 190 70' 'cstyle 139' 'm pick 347 251 347 283' \
  'shot dialog' 'm key alt+i' 'shot defined' "$OK"
"$H/wn" stop > /dev/null
