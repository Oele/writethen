#!/bin/bash
# MK9: whether a document keeps that Show Invisibles is on. Each variant after a fresh boot; photographs in
# shots/MK9-<v>-*, documents in docs/MK9.
#   four      "a b" typed, View ▸ Show Invisibles, saved and closed, and opened again
#   four22    the same, saved as WriteNow 2.2 (docs/MK9/four22.wn2), which leaves its own window open
#   window    the same, then File ▸ New instead of saving
#   ours      a document in which WriteThen says that it is on
#   ours22    the same as WriteNow 2.2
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
echo "a b" > "$SOURCES/text.txt"
"$HERE/target/release/examples/wnrewrite" --invisibles "$SOURCES/text.txt" "$SOURCES/ours"
"$HERE/target/release/examples/wnrewrite" --invisibles --older "$SOURCES/text.txt" "$SOURCES/ours22"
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
variant ours 'given 2; shot open'
variant ours22 'given d; shot open'
"$H/wn" stop > /dev/null
