#!/bin/bash
# L18: what a decimal stop does with a comma. L17 had "1234,56" once; this has the amounts that are written in
# the Netherlands or Germany, and what else a comma stands in. One document: a decimal stop at 3" in place of
# the default stops at 1.5" and 2", then a paragraph for each text, TAB first. It is typed twice, each time after
# a fresh boot. Prints for each line where its ink begins and ends, in pixels from the paper's left edge
# (216 is the stop); screenshots L18-commas-1 and -2, the document in $WRITETHEN_LAB/docs/L18/commas-1.wn and -2.
#
# The wells and the ruler are as in L7.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L18
m() { "$H/m" "$@"; }
x() { python3 -c "print(round(1 + 72 * $1))"; }
TEXTS=("450" "4.50" "4,50" "1.234,50" "1,234.50" "1,234" "234" "4,-" "4-" "4,50 p.p." "1,23,456" "23456" "1,2" "12"
  "3.50 (see notes 1,2)" "items 1,2 cost 4.50")
mkdir -p "$OUT"
for run in 1 2; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close
  m new
  m click 73 36; sleep 0.8
  m drag "$(x 1.5)" 36 "$(x 1.5)" 100; sleep 0.5
  m drag "$(x 2)" 36 "$(x 2)" 100; sleep 0.5
  m drag 299 53 "$(x 3)" 36; sleep 0.5
  m click 400 300; sleep 0.5; m click 400 300; sleep 0.5
  for text in "${TEXTS[@]}"; do m key Tab; sleep 0.2; m type "$text"; sleep 0.2; m key Return; sleep 0.3; done
  m key Home; sleep 0.8; m move 790 590; sleep 0.3   # shows the start of the document
  shot=$(m shot "L18-commas-$run")
  "$H/savedoc" "L18 commas $run" "$OUT/commas-$run.wn" > /dev/null
  "$PY" - "$shot" "$run" "${TEXTS[@]}" <<'PY'
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("L")
dark = lambda x, y: im.getpixel((x, y)) < 128
ink = [(x, y) for y in range(66, 560) for x in range(20, 600) if dark(x, y)]
# Lines are 16 pixels apart, and a digit begins 3 below the top of its own.
top = min(y for _, y in ink) - 3
for n, text in enumerate(sys.argv[3:]):
    xs = [x - 1 for x, y in ink if (y - top) // 16 == n]
    print(f"run {sys.argv[2]}  {text:22} ink {min(xs)} to {max(xs)}")
PY
done
"$H/wn" stop > /dev/null
