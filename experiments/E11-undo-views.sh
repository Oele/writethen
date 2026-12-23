#!/bin/bash
# E11: does Undo's one step outlive a change of story or view, as T17 found for table cells?
# Each variant types in a new document, photographs the Edit menu before and after Command-Z
# (E11-<v>-menu, E11-<v>-after) and the window after it (E11-<v>), and saves (docs/E11/<v>.wn):
#   notedoc     "Alpha", Insert New Footnote, "One", Document View
#   headdoc     "Alpha", Insert New Header, "Head", Document View
#   docnote     as notedoc without the "One", then "Beta" typed, Footnote View
#   noteins     "Alpha", Insert New Footnote, and nothing else
#   headins     "Alpha", Insert New Header, and nothing else
#   noteinsdoc  as noteins, then Document View
#   docheaddoc  as headdoc without the "Head", "Beta" typed, Header/Footer View, Document View
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/E11
m() { "$H/m" "$@"; }
undo() {
  m move 790 590; sleep 0.3; m hold 91 9 "E11-$name-menu" > /dev/null; sleep 0.5
  m key alt+z; sleep 1.5
  m move 790 590; sleep 0.3; m hold 91 9 "E11-$name-after" > /dev/null; sleep 0.5
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "E11-$name" > /dev/null
  "$H/savedoc" "E11 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  m close
  echo "$name done"
}
NOTE='m key shift+alt+n; sleep 2'
HEADER='m key shift+alt+h; sleep 2'
DOC='m key alt+d; sleep 2'
# Page ▸ Header/Footer View and Footnote View, as V4 chooses them.
NOTES='m menu 382 9 382 59; sleep 2'
HEADERS='m menu 382 9 382 43; sleep 2'
mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant notedoc 'm type Alpha' "$NOTE" 'm type One' "$DOC" undo
variant headdoc 'm type Alpha' "$HEADER" 'm type Head' "$DOC" undo
variant docnote 'm type Alpha' "$NOTE" "$DOC" 'm type Beta' "$NOTES" undo
variant noteins 'm type Alpha' "$NOTE" undo
variant headins 'm type Alpha' "$HEADER" undo
variant noteinsdoc 'm type Alpha' "$NOTE" "$DOC" undo
variant docheaddoc 'm type Alpha' "$HEADER" "$DOC" 'm type Beta' "$HEADERS" "$DOC" undo
