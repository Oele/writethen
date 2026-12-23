#!/bin/bash
# P14: page and footnote numbering from the root tail (spec/file-format.md). Variants are 100
# one-line paragraphs "Line 001" … in Geneva 12 written by WriteThen's writer (three printed
# pages), then patched:
#   start5     the header "Page #" (# the page number field); Starting Page Number (0x130) 5
#   start2odd  a header "Odd" for odd pages only (wnrewrite --odd-header); Starting Page
#              Number 2: is "odd" the page's number or its place?
#   notes5     footnotes "Note one." on Line 010 and "Note two." on Line 020; the footnotes'
#              Starting Number less 1 (0x144) 4
#   noauto     the same footnotes; Auto-Number Footnotes (0x8000 of 0x132) off
# Each is opened in a fresh WriteNow, photographed at the top of its first page (P14-<v>, after
# ten clicks on the up arrow), Page Setup photographed (P14-<v>-setup) and cancelled, and
# printed to $WRITETHEN_LAB/docs/P14/<v>.ps. Nothing is saved. Give variant names to run only
# those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P14
SHARED=$LAB/shared/P14
SOURCES=$LAB/sources/P14
m() { "$H/m" "$@"; }
UP="621 69"
VARIANTS=${*:-start5 start2odd notes5 noauto}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  case $v in
    start5) opts=(--header "Page #"); notes='{}';;
    start2odd) opts=(--odd-header Odd); notes='{}';;
    notes5|noauto) opts=(); notes="{10: 'Note one.', 20: 'Note two.'}";;
  esac
  "$PY" -c "
import sys; notes = $notes
open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i + ('^' + notes[i] if i in notes else '') for i in range(1, 101)))" \
    "$SOURCES/$v.txt"
  "$HERE/target/release/examples/wnrewrite" "${opts[@]}" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, struct, sys
out, v = sys.argv[1], sys.argv[2]
p = os.path.join(out, v)
d = bytearray(open(p, 'rb').read())
root = struct.unpack('>I', d[0x14:0x18])[0] + 16
u16 = lambda at, n: d.__setitem__(slice(root + at, root + at + 2), struct.pack('>H', n))
if v == 'start5': u16(0x130, 5)
if v == 'start2odd': u16(0x130, 2)
if v == 'notes5': u16(0x144, 4)
if v == 'noauto': u16(0x132, struct.unpack('>H', d[root + 0x132:root + 0x134])[0] & ~0x8000)
open(p, 'wb').write(d)
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
done
for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P14:$v"
  sleep 3
  for _ in $(seq 1 10); do m click $UP; sleep 0.4; done
  m move 790 590; sleep 0.3; m shot "P14-$v" > /dev/null
  m key alt+shift+u; sleep 3
  m move 790 590; sleep 0.3; m shot "P14-$v-setup" > /dev/null
  m key alt+period; sleep 2
  if "$H/printps" "P14 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
