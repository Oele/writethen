#!/bin/bash
# MK7: which kept paragraphs are one run (spec/file-format.md, "The main text"). Per variant a new document of
# the lines "one" to "four" after a fresh boot, logged (docs/MK7/<v>.log) and saved (<v>.wn), whose main text
# index tells the runs apart. "Keep N" is Keep on Same Page with the insertion point in line N, "keep N-M" with
# both lines selected.
#   apart      keep 2, keep 3
#   up         keep 3, keep 2
#   joined     keep 2, keep 3, keep 2-3
#   grow       keep 1-2, keep 2-3
#   again      keep 1-3, keep 2
#   allow      keep 1-3, Allow to Cross Page in 2
#   join       keep 2, keep 3, Backspace at the start of 3
#   return     keep 2, keep 3, Return at the start of 3
#   returnend  keep 2, keep 3, Return in "t|wo"
#   delete     keep 2, keep 3, the end of 2 and the start of 3 selected and typed over
#   picture    keep 1-3, a picture before 2
#   copy       keep 2, keep 3, both copied and pasted at the end of 4
#   break      keep 1-3, a page break before 3, Backspace
#   broken     as break, without the Backspace
#   brokenmid  keep 1-3, a page break in "th|ree"
#   brokentwo  keep 1-3, a page break before 2
#   brokenend  keep 1-3, a page break at the end of 2
#   returnrun  keep 1-3, Return at the end of 2
#   hline      a horizontal line before 2, keep 2, Allow to Cross Page
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/MK7
m() { "$H/m" "$@"; }
ONLY=" $* "
mkdir -p "$OUT"
"$PY" "$H/testpict" "$LAB/shared/G1"
insert() {
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
# The lines are at 72, 88, 104 and 120; a click at x 76 is in the first letter, at 300 behind the text.
at() { m click "${2:-300}" $((56 + 16 * $1)); sleep 1; }
keep() { # keep N [M]
  if [ $# = 2 ]; then m click 74 $((56 + 16 * $1)); sleep 1; m sclick 300 $((56 + 16 * $2)); sleep 0.5; else at "$1"; fi
  m key alt+shift+k; sleep 0.5
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type one; m key Return; m type two; m key Return; m type three; m key Return; m type four; sleep 0.5
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "MK7-$name" > /dev/null
  "$H/savedoc" "MK7 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
variant apart 'keep 2' 'keep 3'
variant up 'keep 3' 'keep 2'
variant joined 'keep 2' 'keep 3' 'keep 2 3'
variant grow 'keep 1 2' 'keep 2 3'
variant again 'keep 1 3' 'keep 2'
variant allow 'keep 1 3' 'at 2; m key alt+shift+a'
variant join 'keep 2' 'keep 3' 'at 3 73; m key alt+Left; m key BackSpace'
variant return 'keep 2' 'keep 3' 'at 3; m key alt+Left; m key Return; m type new'
variant returnend 'keep 2' 'keep 3' 'at 2; m key Left Left; m key Return'
variant delete 'keep 2' 'keep 3' 'at 2; m key Left; m key shift+Right shift+Right shift+Right; m type X'
variant picture 'keep 1 3' 'at 2; m key alt+Left; insert box'
variant copy 'keep 2' 'keep 3' 'm click 74 88; sleep 1; m sclick 300 104; m key alt+c' 'at 4; m key alt+v; sleep 1'
variant break 'keep 1 3' 'at 3; m key alt+Left; m key alt+shift+b; sleep 1; m key BackSpace; sleep 1'
variant broken 'keep 1 3' 'at 3; m key alt+Left; m key alt+shift+b; sleep 1'
variant brokenmid 'keep 1 3' 'at 3; m key alt+Left; m key Right Right; m key alt+shift+b; sleep 1'
variant brokenend 'keep 1 3' 'at 2; m key alt+shift+b; sleep 1; m type new'
variant returnrun 'keep 1 3' 'at 2; m key Return; m type new'
variant hline 'at 2; m key alt+Left; m menu 139 9 170 203; sleep 1.5; m click 481 294; sleep 1; m key Up; m key alt+shift+k; sleep 0.5; m key alt+shift+a'
variant brokentwo 'keep 1 3' 'at 2; m key alt+Left; m key alt+shift+b; sleep 1'
"$H/wn" stop > /dev/null
