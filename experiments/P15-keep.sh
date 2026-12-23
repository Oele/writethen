#!/bin/bash
# P15: how Keep on Same Page places text on the pages. Each variant is a document of one-line
# paragraphs "Line 001" … in Geneva 12 (39 lines fill the first page, P5), written by
# WriteThen's writer onto the shared volume with some paragraphs kept, opened in a fresh
# WriteNow and printed to PostScript ($WRITETHEN_LAB/docs/P15/<v>.ps), once each:
#   keep37    lines 037 to 042 kept, a run across the first page's end
#   keep39    line 039 alone kept (it fits on the first page)
#   keeplong  lines 020 to 070 kept, a run longer than a page
#   keeppara  lines 001 to 035, then one kept paragraph of about eight lines, then lines up to
#             100: the paragraph crosses the first page's end
#   para      the same without the keep
# The document is not saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P15
SHARED=$LAB/shared/P15
SOURCES=$LAB/sources/P15
m() { "$H/m" "$@"; }

VARIANTS=${*:-keep37 keep39 keeplong keeppara para}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, sys
out, v = sys.argv[1], sys.argv[2]
kept = {'keep37': range(37, 43), 'keep39': range(39, 40), 'keeplong': range(20, 71)}.get(v, ())
lines = []
for i in range(1, 101):
    line = 'Line %03d' % i
    if v in ('keeppara', 'para') and i == 36:
        words = ' '.join('word%02d' % k for k in range(1, 81))
        line = ('~' if v == 'keeppara' else '') + 'Paragraph ' + words
    elif i in kept:
        line = '~' + line
    lines.append(line)
open(os.path.join(out, v + '.txt'), 'w').write('\n'.join(lines))
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
  "$HERE/target/release/examples/wnrewrite" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P15:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P15-$v" > /dev/null
  if "$H/printps" "P15 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
