#!/bin/bash
# ST10: what is selected after a paragraph style is chosen, in a text with more paragraphs. Each
# variant is a new document of three paragraphs, "Alpha", "Bravo" and "Charlie", logged for the
# core's replay tests (docs/ST10/<variant>.log) and saved (<variant>.wn). After the command "#"
# is typed over what is selected:
#   first      the insertion point in "Alpha", Paragraph Styles ▸ Header Style
#   firsttwo   a selection from "Alpha" into "Bravo", Header Style
#   last       the insertion point in "Charlie", Header Style
#   new        in "Alpha", ⇧⌘Y, Return
#   remove     in "Alpha", Paragraph Styles ▸ Remove
#   cell       "a", Return, "b" in a table's first cell, the insertion point in "a", Header Style
#   saved      as first, but nothing typed: the selection is in the file
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/ST10
SHARED=$LAB/shared/ST10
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
  m move 790 590; sleep 0.5; m shot "ST10-$name" > /dev/null
  "$H/savedoc" "ST10 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
NEW='m key shift+alt+y; sleep 2'
OK='m key Return; sleep 1.5'
THREE='m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; sleep 0.5'
IN='m click 90 72; sleep 0.8'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant first "$THREE" "$IN" 'pstyle 219' "m type '#'"
variant firsttwo "$THREE" "$IN" 'm sclick 90 88' 'pstyle 219' "m type '#'"
variant last "$THREE" 'pstyle 219' "m type '#'"
variant new "$THREE" "$IN" "$NEW" "$OK" "m type '#'"
variant remove "$THREE" "$IN" 'pstyle 139' "m type '#'"
variant cell 'm key alt+shift+t; sleep 1; m key Return; sleep 1.5' 'm type a; m key Return; m type b' \
  'm key Up; sleep 0.5' 'pstyle 219' "m type '#'"
variant saved "$THREE" "$IN" 'pstyle 219'
"$H/wn" stop > /dev/null
