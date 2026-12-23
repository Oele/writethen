#!/bin/bash
# MK6: which break and which Keep on Same Page stays when a whole paragraph is deleted with its
# mark. Each variant is a new document, logged for the core's replay tests
# (docs/MK6/<variant>.log) and saved (<variant>.wn). The paragraph is selected from its start to
# the start of the next one (⇧↓), then Delete:
#   breaknext   "Alpha", Page Break, "Bravo", Return, "Charlie"; "Alpha" goes
#   breakown    the same, "Bravo" goes
#   breakalone  "Alpha", Page Break, "Bravo", Page Break, "Charlie"; "Bravo" goes
#   keepown     "Alpha", Return, "Bravo", Return, "Charlie", "Bravo" kept; it goes
#   keepnext    the same, "Alpha" goes
#   breaktyped  as breakown, "#" typed over it instead
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/MK6
SHARED=$LAB/shared/MK6
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "MK6-$name" > /dev/null
  "$H/savedoc" "MK6 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
BREAKS='m type Alpha; m key shift+alt+b; sleep 1; m type Bravo; m key Return; m type Charlie; sleep 0.5'
# From the end of "Charlie" to the start of "Bravo" or "Alpha": 7 and 6 or 12 to the left.
BRAVO='for _ in $(seq 13); do m key Left; done; sleep 0.3'
ALPHA='for _ in $(seq 19); do m key Left; done; sleep 0.3'
WHOLE='m key shift+Down; sleep 0.5'

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant breaknext "$BREAKS" "$ALPHA" "$WHOLE" 'm key BackSpace'
variant breakown "$BREAKS" "$BRAVO" "$WHOLE" 'm key BackSpace'
variant breakalone 'm type Alpha; m key shift+alt+b; sleep 1; m type Bravo; m key shift+alt+b; sleep 1; m type Charlie; sleep 0.5' \
  "$BRAVO" "$WHOLE" 'm key BackSpace'
THREE='m type Alpha; m key Return; m type Bravo; m key Return; m type Charlie; sleep 0.5'
KEPT='m click 90 88; sleep 0.8; m key shift+alt+k; sleep 0.8'
variant keepown "$THREE" "$KEPT" 'm click 90 88; sleep 0.8; m tclick 90 88' 'm key BackSpace'
variant keepnext "$THREE" "$KEPT" 'm tclick 90 72' 'm key BackSpace'
variant breaktyped "$BREAKS" "$BRAVO" "$WHOLE" "m type '#'"
"$H/wn" stop > /dev/null
