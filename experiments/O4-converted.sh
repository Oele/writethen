#!/bin/bash
# O4: what becomes of an older document and of the copy "NAME (WN4)" that WriteNow makes beside it
# when it opens one. A document of WriteNow 2.2 (O2's Paleo) is "letter" on a disk of its own, and
# is opened in a freshly started WriteNow. The variants:
#   close   closed again (File > Close), without a change
#   save    ⌘S without a change
#   typed   "x" typed, then ⌘S: the dialog, and what is in the folder while it is up
#   dont    "x" typed, closed, Don't Save
#   twice   opened, and opened again while its copy is open
#   three   the same document of WriteNow 3 (type nX^2), closed again
# Pictures: O4-VARIANT-N, step by step. docs/O4/VARIANT.log lists the disk after each step.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/O4
m() { "$H/m" "$@"; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
step() { # step WHAT: a picture and the disk's files
  n=$((n + 1)); sleep 3; m move 790 590; sleep 0.3; m shot "O4-$v-$n" > /dev/null
  { echo "$n $1:"; "$PY" - "$WRITETHEN_SECOND_DISK" << 'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
for name, f in v.items():
    if isinstance(f, machfs.File): print('   ', name, f.type.decode('mac_roman'), len(f.data), sep='\t')
PYEOF
  } >> "$OUT/$v.log"
}
"$H/wn" stop > /dev/null
for v in ${*:-close save typed dont twice three}; do
  if [ $v = three ]; then file="$LAB/samples/three/Shatterball_0.29_WN3=letter:nX^2"; else file="$LAB/samples/old/Paleo_WriteNow_2.2=letter:nX^d"; fi
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file"
  "$H/wn" start > /dev/null; m close
  n=0; : > "$OUT/$v.log"
  "$H/opendoc" Work:letter; step opened
  case $v in
    close|three) m key alt+w; step closed;;
    save) m key alt+s; step "after ⌘S";;
    typed) m type x; sleep 1; m key alt+s; step "after ⌘S"; m key Escape; step cancelled;;
    dont) m type x; sleep 1; m discard; step "closed, Don't Save";;
    twice) "$H/opendoc" Work:letter; step "opened again";;
  esac
  "$H/wn" stop > /dev/null
  echo "$v done"
done
