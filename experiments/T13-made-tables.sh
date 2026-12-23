#!/bin/bash
# T13: the tape (tool 7) and Cut in tables that WriteNow made itself. In a table from a file
# that WriteThen wrote, the tape on A1 and A2 lost three cells (T10 column) and Cut of A1 to B2
# lost A1 (T5 cellcut): is that WriteNow, or our file? Each variant after a fresh boot, in a new
# document, logged (docs/T13/<v>.log), photographed (T13-<v>-chosen before the command,
# T13-<v>) and saved (<v>.wn). The document: a table of 3 columns and 3 rows, "A1" to "C3"
# typed in its cells.
#   pair column four row nine   the cells chosen by a drag, tool 7, a click below the table
#   cut        a drag from A1 to B2, Cut, a click below, Paste
#   cutonly    the same without Paste
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T13
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T13-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c cell; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m key alt+shift+t; sleep 1; m dclick 368 331; m type 3; m key Tab; m type 3; m key Return; sleep 1
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do m type "$cell"; m key Tab; done
  m type C3; sleep 0.5
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T13-$name" > /dev/null
  "$H/savedoc" "T13 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
# In a new document the table's rows lie at y 91, 112 and 133 (T3c), below an empty line.
TAPE='step chosen; m click 471 245; sleep 1; step taped; m click 300 560'
variant pair 'm drag 120 91 300 91' "$TAPE"
variant column 'm drag 120 91 120 112' "$TAPE"
variant four 'm drag 120 91 300 112' "$TAPE"
variant row 'm drag 120 112 420 112' "$TAPE"
variant nine 'm drag 120 91 420 133' "$TAPE"
variant cut 'm drag 120 91 300 112' 'step chosen; m key alt+x; sleep 1; step cut' 'm click 300 560' 'm key alt+v; sleep 1'
variant cutonly 'm drag 120 91 300 112' 'step chosen; m key alt+x; sleep 1' 'm click 300 560'
"$H/wn" stop > /dev/null
