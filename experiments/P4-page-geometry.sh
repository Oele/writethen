#!/bin/bash
# P4: what sets the height of a page's text. In P1 to P3 the pages of a long document follow
# one another 631 points apart in the text's own coordinates; 631 is 792 (the paper) less 31
# (the paper below the printable area) less the default header and footer heights of 65.
# Each variant is the same document of 100 one-line paragraphs "Line 001" … in Geneva 12,
# written by WriteThen's writer with other header and footer heights put into the root's tail
# (spec/file-format.md: 0x11e footer, 0x120 header, the same at 0x14e and 0x152, and the flag
# 0x0400 "Set Header/Footer Height" at 0x132). It is opened in a fresh WriteNow, photographed
# and printed to PostScript ($WRITETHEN_LAB/docs/P4/<variant>.ps). Variants:
#   hf65     the defaults, 65 and 65, with the flag set (a control)
#   h108     header 108, footer 65, flag set
#   f108     header 65, footer 108, flag set
#   hf30     header 30, footer 30, flag set
#   h108nf   header 108, footer 65, flag not set
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P4
SHARED=$LAB/shared/P4
SOURCES=$LAB/sources/P4
m() { "$H/m" "$@"; }

VARIANTS=${*:-hf65 h108 f108 hf30 h108nf}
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
header, footer, flag = {'hf65': (65, 65, 1), 'h108': (108, 65, 1), 'f108': (65, 108, 1),
                        'hf30': (30, 30, 1), 'h108nf': (108, 65, 0)}[v]
d = bytearray(open(os.path.join(out, 'lines100'), 'rb').read())
root = struct.unpack('>I', d[0x14:0x18])[0] + 16
def put(at, value):
    d[root + at:root + at + 2] = struct.pack('>H', value)
put(0x11e, footer); put(0x120, header)
if flag:
    put(0x14e, footer); put(0x152, header)
    put(0x132, struct.unpack('>H', d[root + 0x132:root + 0x134])[0] | 0x0400)
open(os.path.join(out, v), 'wb').write(d)
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P4:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P4-$v" > /dev/null
  if "$H/printps" "P4 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
