#!/bin/bash
# C1: clicks in the page above the main text, in Document View (ST1 pnewcenter: a click there
# left the selection as it was). Leaving the ruler (a click on it, then one in the text)
# scrolls the window to the top of the page: the first line's top at y 149, the header band
# (65 points) from y 60 to 125 (spec/editing.md). Each variant once, logged (docs/C1/<v>.log),
# then "X" typed and the document saved:
#   above       "Alpha bravo.", the ruler on and off, a double click on bravo, a click at
#               y 70 (in the empty default header)
#   abovecaret  "Alpha bravo.", the ruler on and off, a second click after "Alpha " (so the
#               insertion point is there), a click at y 70
#   gap         as above, the click at y 137, between the header band and the first line
#   headertext  a document written by WriteThen with the header "Head" (sources/C1/headertext,
#               opened), the ruler on and off, a click on "Head" (x 300, y 117)
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/C1
SHARED=$LAB/shared/C1
SOURCES=$LAB/sources/C1
m() { "$H/m" "$@"; }
ONLY=" $* "
wanted() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }
run() {
  local c; name=$1; shift
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m type X
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "C1-$name" > /dev/null
  "$H/savedoc" "C1 $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}
variant() {
  name=$1; shift
  wanted "$name" || return 0
  m new
  run "$name" "$@"
}
RULER='m click 73 36; sleep 0.8; m click 400 300; sleep 0.8'

mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
printf 'Alpha bravo.' > "$SOURCES/headertext.txt"
"$HERE/target/release/examples/wnrewrite" --header Head "$SOURCES/headertext.txt" "$SOURCES/headertext"
rm "$SOURCES/headertext.txt"
printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/headertext"; head -c 22 /dev/zero >> "$SOURCES/.finf/headertext"

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant above "m type 'Alpha bravo.'" "$RULER" 'm dclick 125 157' 'sleep 0.5' 'm click 125 70'
variant abovecaret "m type 'Alpha bravo.'" "$RULER" 'm click 113 157' 'sleep 0.5' 'm click 125 70'
variant gap "m type 'Alpha bravo.'" "$RULER" 'm click 113 157' 'sleep 0.5' 'm click 125 137'
if wanted headertext; then
  cp "$SOURCES/headertext" "$SHARED/headertext"; cp "$SOURCES/.finf/headertext" "$SHARED/.finf/headertext"
  "$H/opendoc" "Unix:C1:headertext" > /dev/null; sleep 2
  run headertext "$RULER" 'm click 300 117'
fi
"$H/wn" stop > /dev/null
