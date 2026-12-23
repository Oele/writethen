#!/bin/bash
# MK5: what is selected after Keep on Same Page and other commands on whole paragraphs, in a text
# with more paragraphs. Each variant is a new document of three paragraphs, "Alpha", "Bravo" and
# "Charlie", logged for the core's replay tests (docs/MK5/<variant>.log) and saved
# (<variant>.wn). After the command, with the insertion point in "Alpha", "#" is typed over what
# is selected:
#   keep       Keep on Same Page (⇧⌘K)
#   keeptwo    the same with a selection from "Alpha" into "Bravo"
#   allow      ⇧⌘K, a click in "Alpha", Allow to Cross Page (⇧⌘A)
#   ruler      Copy Ruler (⌘1), Paste Ruler (⌘2)
#   keepsaved  as keep, but nothing typed: the selection is in the file
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/MK5
SHARED=$LAB/shared/MK5
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "MK5-$name" > /dev/null
  "$H/savedoc" "MK5 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
THREE='m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; sleep 0.5'
IN='m click 90 72; sleep 0.8'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant keep "$THREE" "$IN" 'm key shift+alt+k' "m type '#'"
variant keeptwo "$THREE" "$IN" 'm sclick 90 88' 'm key shift+alt+k' "m type '#'"
variant allow "$THREE" "$IN" 'm key shift+alt+k; sleep 0.8' "$IN" 'm key shift+alt+a' "m type '#'"
variant ruler "$THREE" "$IN" 'm key alt+1' 'm key alt+2' "m type '#'"
variant keepsaved "$THREE" "$IN" 'm key shift+alt+k'
"$H/wn" stop > /dev/null
