#!/bin/bash
# P11: the Page Wrap Factor in the file. In P9 a page's text window was the page's height less
# the header and footer heights less the Page Wrap Factor less 7 points; spec/file-format.md
# guesses the factor is the root tail's 0x134 (24 in every document so far). Variants are 100
# one-line paragraphs "Line 001" … in Geneva 12 written by WriteThen's writer with another value
# put there: file6, file48, file64 (P9 printed 40/41/19, 37/38/25 and 36/37/27 lines for those
# factors set in Page Setup). Each is opened in a fresh WriteNow; Page Setup is opened to
# photograph the factor it shows (P11-<variant>) and cancelled; then the document is printed to
# PostScript ($WRITETHEN_LAB/docs/P11/<variant>.ps). Nothing is saved. Give variant names to run
# only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P11
SHARED=$LAB/shared/P11
SOURCES=$LAB/sources/P11
m() { "$H/m" "$@"; }

VARIANTS=${*:-file6 file48 file64}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PYEOF'
import os, sys
out = sys.argv[1]
open(os.path.join(out, 'lines100.txt'), 'w').write('\n'.join('Line %03d' % i for i in range(1, 101)))
PYEOF
"$HERE/target/release/examples/wnrewrite" "$SOURCES/lines100.txt" "$SOURCES/lines100"
rm "$SOURCES/lines100.txt"
for v in $VARIANTS; do
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, struct, sys
out, v = sys.argv[1], sys.argv[2]
d = bytearray(open(os.path.join(out, 'lines100'), 'rb').read())
root = struct.unpack('>I', d[0x14:0x18])[0] + 16
d[root + 0x134:root + 0x136] = struct.pack('>H', int(v[len('file'):]))
open(os.path.join(out, v), 'wb').write(d)
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P11:$v"
  sleep 3
  m key alt+shift+u; sleep 3
  m move 790 590; sleep 0.3; m shot "P11-$v" > /dev/null
  m key alt+period; sleep 2
  if "$H/printps" "P11 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
