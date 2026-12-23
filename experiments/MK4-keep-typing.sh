#!/bin/bash
# MK4: what becomes of Keep on Same Page when text is typed on. Per variant a new document after
# a fresh boot, logged (docs/MK4/<v>.log), photographed (MK4-<v>) and saved (<v>.wn), whose
# index says which paragraphs are kept:
#   end       "Alpha bravo" kept, Return at its end, "charlie"
#   middle    the same, Return before "bravo"
#   start     the same, Return at its start
#   twice     the same as end, with one more Return and "delta"
#   joinup    "Alpha", Return, "bravo"; "bravo" kept; Backspace at its start
#   joindown  "Alpha", Return, "bravo"; "Alpha" kept; Delete at its end
#   paste     "Alpha" kept, all of it copied, Return after it, pasted
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/MK4
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "MK4-$name" > /dev/null
  "$H/savedoc" "MK4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
KEEP='m key alt+shift+k; sleep 0.6'
variant end 'm type "Alpha bravo"' "$KEEP" 'm key Right' 'm key Return' 'm type charlie'
variant middle 'm type "Alpha bravo"' "$KEEP" 'm key Right' 'm key Left Left Left Left Left' 'm key Return'
variant start 'm type "Alpha bravo"' "$KEEP" 'm key Left' 'm key Return'
variant twice 'm type "Alpha bravo"' "$KEEP" 'm key Right' 'm key Return' 'm type charlie' 'm key Return' 'm type delta'
variant joinup 'm type Alpha' 'm key Return' 'm type bravo' "$KEEP" 'm key Left' 'm key BackSpace'
variant joindown 'm type Alpha' 'm key Return' 'm type bravo' 'm key Up' "$KEEP" 'm key Right' 'm key Delete'
variant paste 'm type Alpha' "$KEEP" 'm key alt+c' 'm key Right' 'm key Return' 'm key alt+v; sleep 0.8'
"$H/wn" stop > /dev/null
