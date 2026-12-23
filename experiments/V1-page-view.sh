#!/bin/bash
# V1: pages in the document window. P9 showed the second page's top lower in the window the
# larger the Page Wrap Factor, and a grey band between pages. Variants are 100 one-line
# paragraphs "Line 001" … in Geneva 12 written by WriteThen's writer, with root tail fields
# changed as in P4 and P11:
#   base   nothing changed (Page Wrap Factor 24, header and footer 65 points)
#   wrap6  Page Wrap Factor 6 (0x134)      wrap64  Page Wrap Factor 64
#   hf30   header and footer 30 points     h108    header 108 points   f108  footer 108 points
# Each is opened in a fresh WriteNow and photographed: as opened (V1-<v>-open), after ten
# clicks on the vertical scroll bar's up arrow (V1-<v>-top), after Go to Page… 2 (V1-<v>-p2),
# and after six more up-arrow clicks, which bring the first page's end into view (V1-<v>-p2up).
# Nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
SHARED=$LAB/shared/V1
SOURCES=$LAB/sources/V1
m() { "$H/m" "$@"; }
# The up arrow of the document window's vertical scroll bar on the 800x600 screen.
UP="621 69"
shot() { m move 790 590; sleep 0.3; m shot "V1-$1" > /dev/null; }
up() { local i; for i in $(seq 1 "$1"); do m click $UP; sleep 0.4; done; }

VARIANTS=${*:-base wrap6 wrap64 hf30 h108 f108}
mkdir -p "$SHARED/.finf" "$SOURCES/.finf"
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
def put(at, value):
    d[root + at:root + at + 2] = struct.pack('>H', value)
if v.startswith('wrap'):
    put(0x134, int(v[4:]))
elif v != 'base':
    header, footer = {'hf30': (30, 30), 'h108': (108, 65), 'f108': (65, 108)}[v]
    put(0x11e, footer); put(0x120, header); put(0x14e, footer); put(0x152, header)
    put(0x132, struct.unpack('>H', d[root + 0x132:root + 0x134])[0] | 0x0400)
open(os.path.join(out, v), 'wb').write(d)
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:V1:$v"
  sleep 3
  shot "$v-open"
  up 10; shot "$v-top"
  m key shift+alt+g; sleep 1.5; m type 2; m key Return; sleep 2
  shot "$v-p2"
  up 6; shot "$v-p2up"
  echo "$v photographed"
done
"$H/wn" stop > /dev/null
