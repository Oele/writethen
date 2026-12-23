#!/bin/bash
# WP1: where a document opens: how far its window is scrolled, where the insertion point or the selection
# is, and in which view. A document of 80 lines (K4's) is changed at its end ("x" there, so that there is
# something to save), scrolled and selected in, saved, closed and opened again. Pictures
# WP1-<variant>-saved and -open; then "#" is typed (-typed) and saved: docs/WP1/<variant>.wn has the first
# saved file, <variant>-typed.wn the last.
#   start    nothing changed about the place: the window at the start
#   middle   Page Down twice, a click at y 300
#   word     the same with a double click: a word selected
#   range    a selection of ten lines
#   away     a click at y 100 of the first page, then the scroll bar's grey area twice
#   above    Page Down three times, a click, then the grey area above the box three times
#   later    as middle, then after saving scrolled back to the start and closed: nothing to save?
#   header   a header inserted and typed in; saved in Header/Footer View
#   note     the same with a footnote
#   cell     a table at the start; the insertion point in its last cell
#   window   the window made smaller and moved
# Files changed by hand (sources/WP1), opened only:
#   far      the scroll position 0x10a at 20000; far2 at 32767; minus at -100; zero at 0
#   past     the selection's ends past the end of their block; lost: in no block
# Files written by WriteThen (core/examples/wnrewrite), opened only:
#   ours-*   the saved files of middle, word, range, away, above, header, note and cell, read and written
#            again: WriteNow should show and do the same with them; ours-older: middle's as WriteNow 2.2
#   ours-second, ours-run, ours-table: the insertion point at the start of a centred paragraph in bold
#            after a plain one, between plain and bold text, after a table
#   deep     8000 lines, scrolled to 40000 points; deeper to 80000
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/WP1
SHARED=$LAB/shared/WP1
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.7; m shot "WP1-$name-$1" > /dev/null; }
grey() { m click 621 500; sleep 1; }   # below the scroll box
upper() { m click 621 80; sleep 1; }   # above it
opened() { # a file from the lab, put on the shared volume
  rm -f "$SHARED"/* "$SHARED"/.finf/*; mkdir -p "$SHARED/.finf"
  cp "$1" "$SHARED/doc"; { printf 'nX^2nX^n\001\000'; head -c 22 /dev/zero; } > "$SHARED/.finf/doc"
  "$H/opendoc" Unix:WP1:doc; sleep 1.5
}
again() { # saves, closes, and opens again
  shot saved
  "$H/savedoc" "WP1 $name" "$OUT/$name.wn" > /dev/null || { echo "$name: not saved"; return 1; }
  [ -z "${1:-}" ] || eval "$1"
  m close; sleep 1; "$H/opendoc" "Macintosh HD:WP1 $name"; sleep 1.5
}
finish() {
  shot open; m type '#'; sleep 0.7; shot typed
  "$H/savedoc" "WP1 $name 2" "$OUT/$name-typed.wn" > /dev/null || echo "$name: the second not saved"
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  for c in "$@"; do eval "$c" || { echo "$name: stopped at $c"; break; }; sleep 0.5; done
  finish
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
long() { opened "$LAB/sources/K4/long"; }
variant start long again
variant middle long 'm key Next; sleep 1; m key Next; sleep 1; m click 200 300' again
variant word long 'm key Next; sleep 1; m key Next; sleep 1; m dclick 100 300' again
variant range long 'm key Next; sleep 1; m drag 100 200 160 360' again
variant away long 'm click 100 100' 'grey; grey' again
variant above long 'm key Next; sleep 1; m key Next; sleep 1; m key Next; sleep 1; m click 100 300' 'upper; upper; upper' again
variant later long 'm key Next; sleep 1; m click 200 300' 'again "upper; upper; shot scrolled"'
variant header long 'm key shift+alt+h; sleep 1.5; m type Head' again
variant note long 'm key shift+alt+n; sleep 1.5; m type One' again
variant cell 'm new; m key alt+shift+t; sleep 1.5; m key Return; sleep 2; m key Tab; sleep 0.5; m key Tab; m type abc' again
variant window long 'm key Next; sleep 1; m drag 621 590 500 400; sleep 1; m drag 300 50 340 120; sleep 1' again
mkdir -p "$OUT/ours"
mine() { # what wnrewrite makes of its arguments
  "$HERE/target/release/examples/wnrewrite" "$@" "$OUT/ours/$name"; opened "$OUT/ours/$name"
}
for v in middle word range away above header note cell; do variant ours-$v "mine '$OUT/$v.wn'"; done
if [ -e "$OUT/middle.wn" ]; then # WriteNow cannot open one from the shared volume (harness/README.md)
  "$HERE/target/release/examples/wnrewrite" --older "$OUT/middle.wn" "$OUT/ours/older"
  WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk; export WRITETHEN_SECOND_DISK
  "${WRITETHEN_PYTHON:-python3}" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$OUT/ours/older=source:nX^d"
  variant ours-older '"$H/opendoc" Work:source; sleep 3'
  unset WRITETHEN_SECOND_DISK
fi
printf 'plain\nbold center|Second\nplain <bold|text> after\n' > "$OUT/formats.txt"
variant ours-second "mine --marks --at 1,0 '$OUT/formats.txt'"
variant ours-run "mine --marks --at 2,6 '$OUT/formats.txt'"
variant ours-table "mine --at 1,0 '$OUT/cell.wn'"
seq -f 'Line %05.0f' 1 8000 > "$OUT/deep.txt"
variant deep "mine --size 9 --at 4000,0 --scroll 40000 '$OUT/deep.txt'"
variant deeper "mine --size 9 --at 7000,0 --scroll 80000 '$OUT/deep.txt'"
for v in far far2 minus zero past lost; do variant $v "opened '$LAB/sources/WP1/$v'"; done
"$H/wn" stop > /dev/null
