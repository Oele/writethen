#!/bin/bash
# G1: a picture in a document. The pictures are our own, made here: "box", a PICT (version 1)
# of 100 by 60 points with a frame, a filled quarter and a slanted line, and "wide", 600 by 40.
# File ▸ Insert Document/Graphic… puts one into the text. Each variant after a fresh boot,
# logged (docs/G1/<v>.log), photographed (G1-<v>, and steps), saved (<v>.wn) and printed
# (<v>.ps):
#   box        "Alpha ", the picture, " bravo" typed
#   click      the same, a click on the picture, photographed; "x" typed
#   wide       a picture wider than the column
#   own        the picture in a paragraph of its own between two lines
#   resize     a click on the picture, then a drag of its lower right corner 40 points out
#   back       the picture, Backspace, then the Edit menu (G1-back-menu) and Undo
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/G1
SHARED=$LAB/shared/G1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "G1-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf"
"$PY" - "$SHARED" <<'PYEOF'
import os, struct, sys
out = sys.argv[1]
rect = lambda t, l, b, r: struct.pack('>4h', t, l, b, r)
def pict(name, h, w):
    ops = b'\x11\x01' + b'\x01' + struct.pack('>H', 10) + rect(0, 0, h, w)          # version, clip
    ops += b'\x30' + rect(0, 0, h, w)                                             # a frame
    ops += b'\x0a' + b'\xaa\x55' * 4 + b'\x34' + rect(0, 0, h // 2, w // 2)          # a grey quarter
    ops += b'\x20' + struct.pack('>4h', h // 2, w // 2, h - 1, w - 1)              # a line
    ops += b'\xff'
    body = rect(0, 0, h, w) + ops
    data = bytes(512) + struct.pack('>H', len(body) + 2) + body
    open(os.path.join(out, name), 'wb').write(data)
    open(os.path.join(out, '.finf', name), 'wb').write(b'PICTttxt' + bytes(24))
pict('box', 60, 100)
pict('wide', 40, 600)
PYEOF
insert() { # insert NAME: the picture from the shared volume, in the Insert dialog
  (unset M_LOG; OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Unix:G1:$1" > /dev/null)
  printf 'insert\t%s\n' "$1" >> "$M_LOG"; sleep 2; step inserted
}
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "G1-$name" > /dev/null
  "$H/savedoc" "G1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/printps" "G1 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"
  echo "$name done"
}
variant box 'm type "Alpha "' 'insert box' 'm type " bravo"'
variant click 'm type "Alpha "' 'insert box' 'm type " bravo"' 'm click 150 90' 'step clicked' 'm type x'
variant wide 'm type "Alpha "' 'insert wide' 'm type " bravo"'
variant own 'm type "above"' 'm key Return' 'insert box' 'm key Return' 'm type below'
variant resize 'insert box' 'm click 120 90' 'step clicked' 'm drag 173 124 213 164' 'step dragged'
variant back 'm type "Alpha "' 'insert box' 'm key BackSpace' 'step gone' 'm hold 90 9 G1-back-menu > /dev/null' 'm key alt+z'
"$H/wn" stop > /dev/null
