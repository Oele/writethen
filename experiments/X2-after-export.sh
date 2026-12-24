#!/bin/bash
# X2: what a document is after File > Save As in another format. "Bold and plain" is typed, the
# first word in bold, and the document saved as "X2 <v>"; then pictures of the window (X2-<v>-saved) and
# the File menu (-menu), " more" typed, Command-S, a picture (-again), and after a click on what
# may have come up the file is copied out (docs/X2/<v>.out); then Command-W, a picture (-close).
#   writenow text textlb rtf macwrite   the format
#   same      saved as WriteNow and then as Text under the same name
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/X2
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
ONLY=" $* "
variant() {
  local name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new; sleep 1
  m key alt+b; m type Bold; m key alt+b; m type " and plain"; sleep 0.5
  m shot "X2-$name-before" > /dev/null
  for t in "$@"; do
    "$H/savedoc" "X2 $name" "$OUT/$name.$t" "$t" > /dev/null || echo "$name: not saved as $t"
  done
  sleep 1; m shot "X2-$name-saved" > /dev/null
  m hold 53 9 "X2-$name-menu" > /dev/null; sleep 0.5
  m type " more"; sleep 0.5; m key alt+s; sleep 4; m shot "X2-$name-again" > /dev/null
  "${WRITETHEN_PYTHON:-python3}" "$H/getfile" "X2 $name" "$OUT/$name.out" > /dev/null || echo "$name: no file"
  m key alt+w; sleep 3; m shot "X2-$name-close" > /dev/null
  echo "$name done"
}
variant writenow writenow
variant text text
variant textlb textlb
variant rtf rtf
variant macwrite macwrite
variant same writenow text
"$H/wn" stop > /dev/null
