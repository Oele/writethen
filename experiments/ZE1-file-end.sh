#!/bin/bash
# ZE1: does WriteNow leave a document alone that was only looked at, when the file ends at its last block and
# when zeros follow? The documents (the lab's sources/ZE1, made with "ZE1-file-end.sh files") are WriteThen's, a
# short one and one of 200 lines, each as WriteThen writes it (cut) and with zeros up to a multiple of 4096
# bytes (padded). Each variant opens one from Macintosh HD after a fresh boot and closes it again; what the disk
# says of the file, its type, creator, sizes and date, goes to docs/ZE1/<variant>.txt before and after, and the
# file after closing to <variant>.closed. A variant with a 2 after it is the same once more.
#   cut padded longcut longpadded   opened and closed
#   own                             the same with a document that WriteNow saved and closed (what "edit" left)
#   taken                           the same with T7's "before", which WriteNow saved and which was copied off
#                                   the disk while it was still open, 4096 bytes long
#   edit                            the short one, cut: " Tail" typed at its end, saved, closed, and opened
#                                   and closed once more
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/ZE1
SRC=$LAB/sources/ZE1
m() { "$H/m" "$@"; }
look() { "$PY" "$H/look" "$@"; }
files() {
  mkdir -p "$SRC"
  (cd "$HERE/core" && cargo build -q --release --example wnrewrite)
  printf 'Alpha bravo charlie.\nSecond line.' > "$SRC/short.txt"
  for i in $(seq 200); do echo "Line $i of a longer document"; done > "$SRC/long.txt"
  "$HERE/target/release/examples/wnrewrite" "$SRC/short.txt" "$SRC/cut"
  "$HERE/target/release/examples/wnrewrite" "$SRC/long.txt" "$SRC/longcut"
  "$PY" - "$SRC" <<'P'
import sys
for name in ('', 'long'):
    data = open(f'{sys.argv[1]}/{name}cut', 'rb').read()
    open(f'{sys.argv[1]}/{name}padded', 'wb').write(data + bytes(-len(data) % 4096))
P
}
if [ "${1:-}" = files ]; then files; exit; fi
mkdir -p "$OUT"
says() { echo "$1 $("$PY" "$H/getfile" --tree | grep -a "WriteNow 4.0 Folder:extra")" >> "$OUT/$name.txt"; }
open() {
  m key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1
  m type extra; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2
}
shut() { m key alt+w; sleep 4; says closed; }
ONLY=" $* "
variant() { # variant NAME DOCUMENT COMMAND...
  local n
  for n in "$1" "${1}2"; do
    if [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $n "* ]]; then name=$n; run "${@:2}"; fi
  done
}
run() {
  local doc=$1 c dir=$LAB/run/files; shift
  "$H/wn" stop > /dev/null
  rm -rf "$dir"; mkdir -p "$dir/.finf"
  cp "$SRC/$doc" "$dir/extra"; touch -d 2020-01-01 "$dir/extra"
  "$PY" "$H/disk" "$LAB/run/own.dsk" "$dir"
  WRITETHEN_DISK=$LAB/run/own.dsk "$H/wn" start > /dev/null
  m close
  : > "$OUT/$name.txt"; says before
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  "$PY" "$H/getfile" "WriteNow 4.0 Folder:extra" "$OUT/$name.closed" > /dev/null
  cmp "$SRC/$doc" "$OUT/$name.closed" >> "$OUT/$name.txt" 2>&1 || true
  echo "$name done"
}
LOOK='open; m move 790 590; sleep 0.5; m shot "ZE1-$name" > /dev/null'
variant cut cut "$LOOK" shut
variant padded padded "$LOOK" shut
variant longcut longcut "$LOOK" shut
variant longpadded longpadded "$LOOK" shut
cp "$LAB/docs/T7/before.wn" "$SRC/taken"
variant taken taken "$LOOK" shut
[ ! -f "$OUT/edit.closed" ] || cp "$OUT/edit.closed" "$SRC/own"
variant own own "$LOOK" shut
variant edit cut open 'm key alt+Down; sleep 0.5; m type " Tail"; sleep 0.5; m key alt+s; sleep 3; says saved' shut "$LOOK" shut
"$H/wn" stop > /dev/null
