#!/bin/bash
# FW2: whether the format of the Return at a paragraph's end counts for the height of a line with text. In
# FW1 the last line of a paragraph in New York 14 was a pixel higher, when its Return was in Geneva 12.
# WriteThen writes one document (FW2_FILES=1 does that and runs nothing): lines of HHHH in eight fonts and
# sizes, each with six formats for its Return, and a line of Geneva 12 between them. WriteNow prints it, which
# gives every baseline (docs/FW2/marks.ps), and saves it, which records the height (marks.wn).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/FW2
SHARED=$LAB/shared/FW2
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf"
if [ -n "${FW2_FILES:-}" ]; then
  {
    for text in "New York 14" "New York 18" "Geneva 14" "Times 14" "Palatino 14" "Helvetica 18" "Times 9" "Times 12"; do
      for mark in "$text" "Geneva 12" "New York 14" "Times 12" "Geneva 9" "Palatino 18"; do
        echo "Geneva 12 mark=Geneva-12|H $text, ${mark}"
        echo "$text mark=${mark// /-}|HHHH"
      done
    done
    echo "The end"
  } > "$OUT/marks.txt"
  "$REWRITE" "$OUT/marks.txt" "$OUT/marks.own"
  exit
fi
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
cp "$OUT/marks.own" "$SHARED/marks"
printf 'nX^2nX^n\001\000' > "$SHARED/.finf/marks"; head -c 22 /dev/zero >> "$SHARED/.finf/marks"
"$H/opendoc" "Unix:FW2:marks" > /dev/null; sleep 3
"$H/printps" "FW2 marks.ps" "$OUT/marks.ps" > /dev/null
"$H/savedoc" "FW2 marks" "$OUT/marks.wn" > /dev/null
"$H/wn" stop > /dev/null
echo "marks done"
