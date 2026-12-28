#!/bin/bash
# MK9: whether a document keeps that Show Invisibles is on, and Show Markers and Hide Graphics. Each variant after a
# fresh boot; photographs in shots/MK9-<v>-*, documents in docs/MK9.
#   four      "a b" typed, View ▸ Show Invisibles, saved and closed, and opened again
#   four22    the same, saved as WriteNow 2.2 (docs/MK9/four22.wn2), which leaves its own window open
#   window    the same, then File ▸ New instead of saving
#   ours      a document of WriteThen's with a page number and a picture, in which it says that all three are on
#   ours22    the same as WriteNow 2.2, which has no place for Hide Graphics
#   markers   "a " typed, a page number put in, View ▸ Show Markers, saved and closed, and opened again
#   graphics  the same with a picture and View ▸ Hide Graphics
#   both      a page number and a picture, saved with none of the three on, for ours and ours22, which need it
#   both22    the same with Show Markers and Hide Graphics, saved as WriteNow 2.2 (docs/MK9/both22.wn2)
#   default   the first with both, saved as the default document, and File ▸ New
#   at41 at42 at43 at44 at45 at46   that file with 0xff at this place, opened
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/MK9
SOURCES=$LAB/sources/MK9
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "MK9-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT" "$SOURCES"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
variant() { # variant NAME STEP...
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  echo "$name done"
}
given() { # given TYPE: open a document of WriteThen's, on a disk of its own
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$SOURCES/$name=source:nX^$1"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close; "$H/opendoc" Work:source > /dev/null; sleep 3
}
SIGNS='m type "a b"; m key alt+semicolon; sleep 1.5; shot signs'
AGAIN='m close; sleep 1; "$H/opendoc" "Macintosh HD:MK9 $name" > /dev/null; sleep 3; shot again'
variant four "$SIGNS" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn" > /dev/null' "$AGAIN"
variant four22 "$SIGNS" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn2" wn22 > /dev/null'
variant window "$SIGNS" 'm new; m type "a b"; sleep 1; shot new'
MARKER='m type "a "; m menu 135 9 180 139; sleep 0.8; m type " b "'
"$PY" "$H/testpict" "$LAB/shared/G1"
PICTURE='OPENDOC_MENU="53 9 80 59" "$H/opendoc" Unix:G1:box > /dev/null; sleep 2; m type " c"'
SHOWN='m key alt+y; sleep 1; shot shown'
HIDDEN='m menu 382 9 400 155; sleep 1; shot hidden'
variant markers "$MARKER" "$SHOWN" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn" > /dev/null' "$AGAIN"
variant graphics "$PICTURE" "$HIDDEN" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn" > /dev/null' "$AGAIN"
variant both "$MARKER" "$PICTURE" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn" > /dev/null'
variant default "$MARKER" "$PICTURE" "$SHOWN" "$HIDDEN" 'm menu 53 9 80 267; sleep 2.5; m click 509 273; sleep 2.5' 'm closeany || true; sleep 1; m new; sleep 1.5; shot new'
variant both22 "$MARKER" "$PICTURE" "$SHOWN" "$HIDDEN" '"$H/savedoc" "MK9 $name" "$OUT/$name.wn2" wn22 > /dev/null'
for at in 41 42 43 44 45 46; do
  if [ -e "$OUT/both22.wn2" ]; then
    "$PY" -c 'import sys; d = bytearray(open(sys.argv[1], "rb").read()); d[int(sys.argv[3], 16)] = 255; open(sys.argv[2], "wb").write(d)' \
      "$OUT/both22.wn2" "$SOURCES/at$at" "$at"
    variant "at$at" 'given d; shot open'
  fi
done
ON="--markers --invisibles --no-graphics"
if [ -e "$OUT/both.wn" ]; then
  "$HERE/target/release/examples/wnrewrite" $ON "$OUT/both.wn" "$SOURCES/ours"
  "$HERE/target/release/examples/wnrewrite" $ON --older "$OUT/both.wn" "$SOURCES/ours22"
fi
variant ours 'given 2; shot open'
variant ours22 'given d; shot open'
"$H/wn" stop > /dev/null
