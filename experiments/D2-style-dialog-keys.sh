#!/bin/bash
# D2: what the keys of the Size and Style menus do while a style's dialog is open. "Alpha bravo."
# is typed, the dialog opened with New…, and the keys below pressed one after the other, each
# followed by a picture (D2-<variant>-<n>; -0 before the first): the definition on the right says
# what the style has. Then OK; logged and saved as ST5's variants are (docs/D2).
#   char        Character Styles ▸ New…: ⌘K, ⌘K, ⌘J, ⌘H, ⌘H, ⌘L
#   para        Paragraph Styles ▸ New…: the same
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/D2
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() { # name, the submenu's y
  local name=$1 key n=0
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type 'Alpha bravo.'; sleep 0.5
  m submenu 200 9 240 "$2" 410 "$2"; sleep 1.5
  m move 790 590; sleep 0.4; m shot "D2-$name-0" > /dev/null
  for key in alt+k alt+k alt+j alt+h alt+h alt+l; do
    n=$((n + 1)); m key "$key"; sleep 0.8; m shot "D2-$name-$n" > /dev/null
  done
  m key Return; sleep 1.5
  unset M_LOG
  "$H/savedoc" "D2 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant char 139
variant para 123
"$H/wn" stop > /dev/null
