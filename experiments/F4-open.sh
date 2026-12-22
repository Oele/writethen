#!/bin/bash
# F4: which parts of a WriteNow file WriteNow checks when it opens one. Takes a document an
# earlier experiment saved (F1's plain.wn, "Alpha bravo charlie." in Geneva 12), writes copies
# changed in one way each to the Mac's shared volume ("Unix"), opens each with File > Open
# (harness/opendoc), takes a screenshot and saves what WriteNow shows as Text to
# $WRITETHEN_LAB/docs/F4/<variant>.txt. A variant that does not open leaves no text file and a
# screenshot of what WriteNow said. Give variant names as arguments to run only those.
#
#   control   the file as WriteNow saved it
#   zeroa     every block header's second field (offset 4) set to 0
#   zerob     every block header's third field (offset 8) set to 0
#   trimmed   the file cut at the end of its last block (no zero padding)
#   noprev    the root's pointer to the previous root set to 0
#   letter    one letter of the text changed ("Alpha" to "Blpha"), nothing else
#   notype    as control, but with file type TEXT instead of WriteNow's
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/F4
SRC=$LAB/docs/F1/plain.wn
SHARED=$LAB/shared/F4
m() { "$H/m" "$@"; }

ONLY=" $* "
variant() {
  local name=$1
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  # A fresh WriteNow for each document: after one opened from the shared volume was closed,
  # WriteNow was gone (and left a Clipboard-1 file as after a crash). The document is never
  # closed; the next start throws the disk away.
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  "$H/opendoc" "Unix:F4:$name" || true
  sleep 3
  m move 790 590; sleep 0.3; m shot "F4-$name" > /dev/null
  if "$H/savedoc" "F4 $name" "$OUT/$name.txt" text > /dev/null 2>&1; then
    echo "$name opened"
  else
    echo "$name: no document (see shot F4-$name)"
    m key Return; sleep 1   # dismiss an alert, if there is one
  fi
}

mkdir -p "$OUT" "$SHARED/.finf"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
# WriteNow's own file type: save the untitled document and read the type from the disk.
"$H/savedoc" "F4 probe" "$OUT/probe.wn" > /dev/null
DOCTYPE=$("$PY" - "$LAB/run/run.dsk" <<'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
print(v['F4 probe'].type.decode('mac_roman'))
PYEOF
)
echo "WriteNow documents have type $DOCTYPE"
m close
# Build the variants and their Finder info (type, creator, flags).
"$PY" - "$SRC" "$SHARED" "$DOCTYPE" <<'PYEOF'
import os, struct, sys
src, out, doctype = sys.argv[1], sys.argv[2], sys.argv[3].encode('mac_roman')
data = bytearray(open(src, 'rb').read())

def blocks(d):
    at = 0x30
    while at + 16 <= len(d):
        n = struct.unpack('>I', d[at:at + 4])[0]
        if n < 16:
            break
        yield at
        at += n

def end_of_chain(d):
    last = 0x30
    for at in blocks(d):
        last = at + struct.unpack('>I', d[at:at + 4])[0]
    return last

variants = {}
variants['control'] = bytes(data)
d = bytearray(data)
for at in blocks(d):
    d[at + 4:at + 8] = b'\0' * 4
variants['zeroa'] = bytes(d)
d = bytearray(data)
for at in blocks(d):
    d[at + 8:at + 12] = b'\0' * 4
variants['zerob'] = bytes(d)
variants['trimmed'] = bytes(data[:end_of_chain(data)])
d = bytearray(data)
root = struct.unpack('>I', d[0x14:0x18])[0]
d[root + 16:root + 28] = b'\0' * 12
variants['noprev'] = bytes(d)
d = bytearray(data)
i = d.rfind(b'Alpha bravo charlie.')
d[i] = ord('B')
variants['letter'] = bytes(d)
variants['notype'] = bytes(data)
for name, content in variants.items():
    open(os.path.join(out, name), 'wb').write(content)
    t = b'TEXT' if name == 'notype' else doctype
    open(os.path.join(out, '.finf', name), 'wb').write(t + b'nX^n' + b'\x01\x00' + b'\0' * 22)
print(' '.join(variants))
PYEOF

for v in control zeroa zerob trimmed noprev letter notype; do variant "$v"; done
"$H/wn" stop > /dev/null
