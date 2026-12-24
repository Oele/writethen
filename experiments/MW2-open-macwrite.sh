#!/bin/bash
# MW2: what File ▸ Open… makes of a MacWrite document. Each variant is a file made by hand
# (experiments/mw-files.py, one subject each), of type WORD and creator MACA, on a second disk
# (harness/mkdisk). It is opened in a freshly started WriteNow, photographed (MW2-<v>) and saved as
# WriteNow (docs/MW2/<v>.wn, beside the file itself as <v>.mw), to be read with core/examples/wndump.
# Give variant names to run only those; a name that mw-files.py does not know is a MacWrite document
# in $WRITETHEN_LAB/sources/MW2, with its resource fork beside it as NAME.rsrc if it has one.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/MW2
SOURCES=$LAB/sources/MW2
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SOURCES"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
ALL=$("$PY" "$HERE/experiments/mw-files.py" "$SOURCES")
# shellcheck disable=SC2086 # the names hold no spaces
[ $# -gt 0 ] || set -- $ALL
for v in "$@"; do
  file=$SOURCES/$v
  [ -f "$file" ] || { echo "$v: no such file"; continue; }
  if [ -s "$file.rsrc" ]; then file=$file+$file.rsrc; fi
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file=source:WORD:MACA"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 4; m move 790 590; sleep 0.5; m shot "MW2-$v" > /dev/null
    "$H/savedoc" "MW2 $v" "$OUT/$v.wn" > /dev/null 2>&1 || { m shot "MW2-$v-unsaved" > /dev/null; echo "$v: not saved"; }
  else
    m shot "MW2-$v" > /dev/null; echo "$v: does not open"
  fi
  cp "$SOURCES/$v" "$OUT/$v.mw"
  echo "$v done"
done
"$H/wn" stop > /dev/null
