#!/bin/bash
# O2: what WriteNow 4 makes of documents that older versions wrote. The documents are public ones
# from shareware disks and file collections of the time (none of them is in this repository): $LAB/samples/old,
# type nX^d, WriteNow 1 or 2, and $LAB/samples/three, type nX^2, WriteNow 3. Each goes onto a disk of its own
# (harness/mkdisk), is opened with File > Open in a freshly started WriteNow, photographed
# (O2-NAME) and saved as WriteNow (docs/O2/NAME.wn). docs/O2/NAME.files lists the disk it came
# from after it was opened. Give names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/O2
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
ONLY=" $* "
"$H/wn" stop > /dev/null
for kind in old three; do
  type=$([ $kind = old ] && echo nX^d || echo nX^2)
  for f in "$LAB/samples/$kind"/*; do
    name=$(basename "$f")
    if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then continue; fi
    "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$f=source:$type"
    "$H/wn" start > /dev/null; m close
    if "$H/opendoc" Work:source; then
      sleep 4; m move 790 590; sleep 0.5; m shot "O2-$name" > /dev/null
      "$PY" - "$WRITETHEN_SECOND_DISK" > "$OUT/$name.files" <<'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
for name, f in v.items():
    if isinstance(f, machfs.File): print(name, f.type.decode('mac_roman'), f.creator.decode('mac_roman'), len(f.data), len(f.rsrc), sep='\t')
PYEOF
      "$H/savedoc" "O2 doc" "$OUT/$name.wn" > /dev/null 2>&1 || echo "$name: not saved"
    else
      m shot "O2-$name" > /dev/null; echo "$name: does not open"
    fi
    "$H/wn" stop > /dev/null
    echo "$name done"
  done
done
