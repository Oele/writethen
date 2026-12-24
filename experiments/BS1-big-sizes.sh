#!/bin/bash
# BS1: what WriteNow does with a font size that it cannot make itself, as a damaged file can have. WriteThen
# writes the documents (BS1_FILES=1 does that and runs nothing); WriteNow opens each after a fresh boot, is
# photographed (BS1-<v>), saves it (docs/BS1/<v>.wn), which shows the sizes it kept, and prints it (<v>.ps).
#   big      lines in 126, 127, 128, 129, 200, 255 and 256 points
#   huge     lines in 300, 1000 and 24950 points; the harness says that it was not saved, as there is a letter
#            where it looks for white, but it was
#   largest  a line in 126 points, all chosen, ⌘K five times: the largest size that WriteNow makes
#   ny pc    ordinary sizes, for the eye: a sentence in New York, Times, Helvetica and Geneva, and in Palatino,
#            Chicago and others, plain and bold in 12 and 14 points, to see how large and how dense letters are
# Give variant names to run only those; any <v>.own that lies there can be one.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/BS1
SHARED=$LAB/shared/BS1
VARIANTS=${*:-big huge largest ny pc}
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf"
if [ -n "${BS1_FILES:-}" ]; then
  sizes() { for size in "$@"; do echo "Geneva 12|$size"; echo "Times $size|Hx"; done; echo "Geneva 12|The end"; }
  sizes 126 127 128 129 200 255 256 > "$OUT/big.txt"
  sizes 300 1000 24950 > "$OUT/huge.txt"
  echo "Times 126|Hx" > "$OUT/largest.txt"
  text='We have been busy here. John has finished painting the kitchen, in a colour that the shop calls "Winter Wheat" and that everyone else calls yellow, and the children go back to school on Monday.'
  looks() { for look in "$@"; do echo "$look|$text"; done; }
  looks "New York 12" "New York 12 bold" "New York 14" "New York 14 bold" "Times 14" "Times 14 bold" "Helvetica 12 bold" "Geneva 12 bold" > "$OUT/ny.txt"
  looks "Palatino 12" "Palatino 12 bold" "Palatino 14" "Palatino 14 bold" "Chicago 12" "Chicago 12 bold" "Geneva 14 bold" "Helvetica 14 bold" "Courier 12 bold" > "$OUT/pc.txt"
  for v in big huge largest ny pc; do "$REWRITE" "$OUT/$v.txt" "$OUT/$v.own"; done
  exit
fi
for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$OUT/$v.own" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:BS1:$v" > /dev/null || echo "$v: not opened"
  sleep 5
  if [ "$v" = largest ]; then
    m key alt+a; sleep 0.5; for _ in 1 2 3 4 5; do m key alt+k; sleep 1; done
  fi
  m move 790 590; sleep 0.5; m shot "BS1-$v" > /dev/null
  "$H/savedoc" "BS1 $v" "$OUT/$v.wn" > /dev/null || echo "$v: not saved"
  # After it an alert says that something near the paper's edge may not have been printed.
  "$H/printps" "BS1 $v.ps" "$OUT/$v.ps" > /dev/null || echo "$v: not printed"
  m shot "BS1-$v-after" > /dev/null
  echo "$v done"
done
"$H/wn" stop > /dev/null
