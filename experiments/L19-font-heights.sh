#!/bin/bash
# L19: how far each of WriteNow's fonts reaches above and below the baseline: in every size from 4 to 127 points, and
# with styles in seven sizes. WriteThen writes a document for each font (experiments/font-heights.py and
# core/examples/wnrewrite): lines as high as their letters, each between two of Geneva 12. It is opened in a freshly
# started WriteNow and printed (docs/L19/<v>.ps); the document as WriteThen wrote it is <v>.own. `font-heights.py read`
# works the measures out.
# Give fonts, as chicago or newyork, to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
REWRITE=${WNREWRITE:-$HERE/target/release/examples/wnrewrite}
OUT=$LAB/docs/${L19_OUT:-L19}
SHARED=$LAB/shared/L19
SOURCES=$LAB/sources/L19
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
"$PY" "$HERE/experiments/font-heights.py" texts "$SOURCES"
for v in ${*:-chicago courier geneva helvetica monaco newyork palatino symbol times}; do
  "$REWRITE" "$SOURCES/$v.txt" "$OUT/$v.own"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$OUT/$v.own" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L19:$v" > /dev/null; sleep 3
  m shot "L19-$v" > /dev/null
  "$H/printps" "L19 $v.ps" "$OUT/$v.ps" > /dev/null || echo "$v: not printed"
  echo "$v done"
done
"$H/wn" stop > /dev/null
"$PY" "$HERE/experiments/font-heights.py" read "$OUT"
