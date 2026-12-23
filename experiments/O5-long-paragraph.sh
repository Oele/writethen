#!/bin/bash
# O5: how long a paragraph may be in a document saved as WriteNow 2.2 (O1's F8 onepara, of 50000
# characters, brought an alert). Each variant is a number: a text file with one paragraph of so many
# characters, on a disk of its own, is opened in a freshly started WriteNow and saved as
# WriteNow 2.2 (docs/O5/NUMBER.wn2). Pictures: O5-NUMBER.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/O5
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
"$H/wn" stop > /dev/null
for n in ${*:-16000 32000 32700 32760 32800 40000}; do
  "$PY" -c "import sys; n = int(sys.argv[1]); print(''.join('%05d words ' % i for i in range(n // 12 + 1))[:n], end='\r')" "$n" > "$LAB/run/long.txt"
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$LAB/run/long.txt=source:TEXT"
  "$H/wn" start > /dev/null; m close
  "$H/opendoc" Work:source
  sleep 2; m key Return; sleep 4   # no line breaks inserted: a carriage return ends a paragraph
  m shot "O5-$n-opened" > /dev/null
  "$H/savedoc" "O5 doc" "$OUT/$n.wn2" wn22 > /dev/null 2>&1 || echo "$n: not saved"
  m shot "O5-$n" > /dev/null
  "$H/wn" stop > /dev/null
  echo "$n: $(stat -c %s "$OUT/$n.wn2" 2> /dev/null || echo no) bytes"
done
