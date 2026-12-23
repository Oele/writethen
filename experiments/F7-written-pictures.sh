#!/bin/bash
# F7: does WriteNow open the pictures, horizontal lines and raised text that WriteThen writes?
# As F6: each variant is written by WriteThen onto the Mac's shared volume, opened in a freshly
# started WriteNow, photographed (F7-<variant>), saved again to $WRITETHEN_LAB/docs/F7/<variant>.wn
# and printed (<variant>.ps); <variant>.written is what WriteThen wrote. A variant that does not
# open leaves no .wn file.
#
# Documents of earlier experiments read and written anew (core/examples/wnrewrite): box and own
# (G1), two and size24 (G2), corner, bottom and inside (G3), lines and cells (H2), raised (L10
# mixed), keep (MK4 twice).
# The keys and clicks of earlier experiments replayed in WriteThen (core/examples/wnreplay), so
# that everything in the document is WriteThen's own: r-lines, r-fills, r-mixed and r-cells (H2),
# r-copy (G2), r-corner and r-inside (G3), r-raised (L10 mixed).
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/F7
SHARED=$LAB/shared/F7
PY=${WRITETHEN_PYTHON:-python3}
m() { "$H/m" "$@"; }

ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite --example wnreplay)
"$PY" "$H/testpict" "$LAB/shared/G1"
BIN=$HERE/target/release/examples
declare -A SOURCE=(
  [box]=G1/box [own]=G1/own [two]=G2/two [size24]=G2/size24 [corner]=G3/corner [bottom]=G3/bottom
  [inside]=G3/inside [lines]=H2/lines [cells]=H2/cells [raised]=L10/mixed [keep]=MK4/twice
  [r-lines]=H2/lines [r-fills]=H2/fills [r-mixed]=H2/mixed [r-cells]=H2/cells [r-copy]=G2/copy
  [r-corner]=G3/corner [r-inside]=G3/inside [r-raised]=L10/mixed
)
ORDER="box own two size24 corner bottom inside lines cells raised keep r-lines r-fills r-mixed r-cells r-copy r-corner r-inside r-raised"
for name in $ORDER; do
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then continue; fi
  if [[ $name == r-* ]]; then
    "$BIN/wnreplay" "$LAB/docs/${SOURCE[$name]}.log" "$SHARED/$name"
  else
    "$BIN/wnrewrite" "$LAB/docs/${SOURCE[$name]}.wn" "$SHARED/$name"
  fi
  cp "$SHARED/$name" "$OUT/$name.written"
  printf 'nX^2nX^n\x01\x00%22s' '' | tr ' ' '\0' > "$SHARED/.finf/$name"
  # A fresh WriteNow for each document, never closed (see F4).
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  "$H/opendoc" "Unix:F7:$name" || true
  sleep 3
  m move 790 590; sleep 0.3; m shot "F7-$name" > /dev/null
  if "$H/savedoc" "F7 $name" "$OUT/$name.wn" > /dev/null 2>&1; then
    "$H/printps" "F7 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"
    echo "$name opened"
  else
    echo "$name: no document (see shot F7-$name)"
  fi
done
"$H/wn" stop > /dev/null
