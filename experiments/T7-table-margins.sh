#!/bin/bash
# T7: where a table stands, and how wide a new one is, beside paragraphs with other margins. In
# new documents, each variant after a fresh boot, logged (docs/T7/<v>.log), photographed
# (T7-<v>, and T7-<v>-table right after Insert Table) and saved (<v>.wn). A table of 3 columns
# and 2 rows; "margin" is the ruler's left-margin marker dragged from 1" to 2".
#   both       "Alpha", margin, Insert Table: is the table narrower, and where is it?
#   before     "Alpha", Insert Table, then margin in "Alpha": does the table move?
#   after      "Alpha", Insert Table, "Bravo" after it, margin in "Bravo": does the table move?
#   right      "Alpha", the right-margin marker dragged from 7.5" to 5", Insert Table
#   first      "Alpha", the first-line marker dragged from 1" to 2", Insert Table
#   top        Insert Table in an empty document, "Bravo" after it, margin in "Bravo"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/T7
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T7-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T7-$name" > /dev/null
  "$H/savedoc" "T7 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
RULER='m click 73 36; sleep 0.8'          # the first click on the ruler only activates it
MARGIN='m drag 73 36 145 36; sleep 0.8'
# Leaving the ruler scrolls the window to the top of the page; ⌘↑ and typing show the text.
TABLE='m key alt+shift+t; sleep 1; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1; step table'
variant both 'm type Alpha' "$RULER" "$MARGIN" 'm click 300 300' 'm key alt+Down' "$TABLE"
variant before 'm type Alpha' "$TABLE" 'm click 300 72' "$RULER" "$MARGIN" 'm click 300 300'
variant after 'm type Alpha' "$TABLE" 'm click 300 560' 'm type Bravo' "$RULER" "$MARGIN" 'm click 300 300'
variant right 'm type Alpha' "$RULER" 'm drag 541 36 361 36; sleep 0.8' 'm click 300 300' 'm key alt+Down' "$TABLE"
variant first 'm type Alpha' "$RULER" 'm drag 73 41 145 41; sleep 0.8' 'm click 300 300' 'm key alt+Down' "$TABLE"
variant top "$TABLE" 'm click 300 560' 'm type Bravo' "$RULER" "$MARGIN" 'm click 300 300'
"$H/wn" stop > /dev/null
