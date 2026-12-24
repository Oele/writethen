#!/bin/bash
# RT4: what File ▸ Open… makes of a picture that RTF gives twice, as PNG and as a QuickDraw picture. Made and
# read like the variants of RT2: photographed (RT4-<v>) and saved as WriteNow (docs/RT4/<v>.wn).
#   pair     {\*\shppict PNG}{\nonshppict PICT}, the way programs of today write it
#   turned   the same with the QuickDraw picture first
#   plain    both without words round them
#   pict     the QuickDraw picture alone
#   png      {\*\shppict PNG} alone
# Give variant names to run only those; a file that lies in sources/RT4 can be one.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/RT4
SOURCES=$LAB/sources/RT4
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SOURCES"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
PICT='{\pict\macpict\picw20\pich10\picwgoal400\pichgoal200
002500000000000a0014110101000a00000000000a00143100000000000a0014ff}'
PNG='{\pict\pngblip\picw1\pich1\picwgoal400\pichgoal400
89504e470d0a1a0a0000000d4948445200000001000000010802000000907753de0000000c49444154789c63f8cfc0000003010100c9fe92ef0000000049454e44ae426082}'
rtf() {
  printf '%s' '{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}{\*\generator WriteThen;}\pard\plain\fs24 one ' "$2" \
    ' two\par}' > "$SOURCES/$1.$$"
  mv "$SOURCES/$1.$$" "$SOURCES/$1"
}
rtf pair "{\\*\\shppict$PNG}{\\nonshppict$PICT}"
rtf turned "{\\nonshppict$PICT}{\\*\\shppict$PNG}"
rtf plain "$PNG$PICT"
rtf pict "$PICT"
rtf png "{\\*\\shppict$PNG}"
[ $# -gt 0 ] || set -- pair turned plain pict png
for v in "$@"; do
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$SOURCES/$v=source:TEXT:MSWD"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 4; m move 790 590; sleep 0.5; m shot "RT4-$v" > /dev/null
    "$H/savedoc" "RT4 $v" "$OUT/$v.wn" > /dev/null 2>&1 || { m shot "RT4-$v-unsaved" > /dev/null; echo "$v: not saved"; }
  else
    m shot "RT4-$v" > /dev/null; echo "$v: does not open"
  fi
  echo "$v done"
done
"$H/wn" stop > /dev/null
