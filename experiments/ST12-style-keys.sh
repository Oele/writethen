#!/bin/bash
# ST12: function keys as styles' keys. "Alpha bravo charlie.", Return, "Delta echo." is typed, a
# style made with New… and Size ▸ 18, a key picked in its dialog, OK; then the key is pressed.
# (ST4b keyf5 pressed ⌘F5 without knowing: see `m key`.) Each after a fresh boot, saved as
# docs/ST12/<variant>.wn with the log of what was done.
#   f5 f6 f12    a paragraph style with F5, F6 or F12; a click in the first paragraph; the key
#   shift option command   F5 with that key held
#   optiondigit  ⌥⌘5, with the style's key ⌘5; Size ▸ 24 in what comes up, OK
#   optionmenu   Table Style chosen in the submenu with ⌥ held, OK
#   character    a character style (18 points) with F6, made with "Alpha" selected; "Delta"
#                selected, F6
#   twokeys      a paragraph style with F5 and a second one of 9 points with F5 too: which one
#                the key applies
#   dialog       F5 pressed in the dialog of a second new style: whether it does anything
#   shiftu       the item after ⇧⌘S, read as ⇧⌘U at first, and ⇧⌘U pressed, which is Page Setup's
#   shiftv       the same item, which is ⇧⌘V as its record says, and ⇧⌘V pressed
#   unused       F7, F1 and F4 with no style on them, "bravo" selected
#   edit         "bravo" selected, F3, a click behind "echo.", F4; "Alpha" selected, F2, a click
#                behind "Delta", F4 and F1 (F1 to F4 are Undo, Cut, Copy and Paste)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/ST12
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
TEXT="m type 'Alpha bravo charlie.'; m key Return; m type 'Delta echo.'"
key() { m pick 265 229 265 $(( 420 + 16 * ($1 - 5) )); sleep 0.5; } # F5 at y 420
NEW18='pstyle 123; sleep 1; size 91'
ONLY=" $* "
variant() {
  local c last; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  last=${*: -1}
  for c in "${@:1:$#-1}"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.5; m shot "ST12-$name-before" > /dev/null
  eval "$last"; sleep 1.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "ST12-$name" > /dev/null
  "$H/savedoc" "ST12 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
OK='m key Return; sleep 1.5'
FIRST='m click 80 70'
variant f5 "$TEXT" "$NEW18" 'key 5' "$OK" "$FIRST" 'm key F5'
variant f6 "$TEXT" "$NEW18" 'key 6' "$OK" "$FIRST" 'm key F6'
variant f12 "$TEXT" "$NEW18" 'key 12' "$OK" "$FIRST" 'm key F12'
variant shift "$TEXT" "$NEW18" 'key 5' "$OK" "$FIRST" 'm key shift+F5'
variant option "$TEXT" "$NEW18" 'key 5' "$OK" "$FIRST" 'm key super+F5'
variant command "$TEXT" "$NEW18" 'key 5' "$OK" "$FIRST" 'm key alt+F5'
variant optiondigit "$TEXT" "$NEW18" 'm pick 265 229 265 260' "$OK" "$FIRST" \
  'm key alt+super+5; sleep 2; m shot ST12-optiondigit-open > /dev/null; size 107; m key Return'
variant optionmenu "$TEXT" "$NEW18" "$OK" "$FIRST" \
  'm osubmenu 200 9 240 123 410 235; sleep 1; m shot ST12-optionmenu-open > /dev/null; m key Return'
variant character "$TEXT" 'm dclick 90 70' 'cstyle 139; sleep 1; size 91' 'key 6' 'm shot ST12-character-dialog > /dev/null' "$OK" \
  'm dclick 90 88' 'm key F6'
variant twokeys "$TEXT" "$NEW18" 'key 5' "$OK" 'pstyle 123; sleep 1; size 27' 'm popup 265 229 ST12-twokeys-menu > /dev/null' 'key 5' 'm shot ST12-twokeys-dialog > /dev/null' "$OK" "$FIRST" 'm key F5'
variant dialog "$TEXT" "$NEW18" 'key 5' "$OK" "$FIRST" 'pstyle 123; sleep 1' 'm key F5; sleep 1; m shot ST12-dialog-open > /dev/null; m key Return'
variant shiftu "$TEXT" "$NEW18" 'm pick 265 229 265 404' "$OK" "$FIRST" 'm key alt+shift+u; sleep 2; m shot ST12-shiftu-open > /dev/null; m key alt+period'
variant shiftv "$TEXT" "$NEW18" 'm pick 265 229 265 404' "$OK" "$FIRST" 'm key alt+shift+v'
variant unused "$TEXT" 'm dclick 125 70' 'm key F7; sleep 0.5; m key F1; sleep 0.5; m key F4'
variant edit "$TEXT" 'm dclick 125 70' 'm key F3' 'm click 300 88' 'm key F4; sleep 0.5; m shot ST12-edit-pasted > /dev/null' \
  'm dclick 90 70' 'm key F2; sleep 0.5; m shot ST12-edit-cut > /dev/null' 'm click 300 88' 'm key F4; sleep 0.5; m shot ST12-edit-again > /dev/null' 'm key F1'
"$H/wn" stop > /dev/null
