#!/bin/bash
# ST9: styles edited and deleted in a document with a table: does the cells' text follow, and
# do their rows? And do the header and footer shrink with their text? In a document that
# WriteThen makes and WriteNow opens (T5's: "above", a 3 by 3 table of A1 to C3, "below");
# after a fresh boot, each variant logged (docs/ST9/<v>.log), photographed (ST9-<v>) and saved
# (<v>.wn). On the screen "above" is at y 72, the cells at x 120, 300, 420 and y 91, 112, 133.
# In the Edit/Delete Style dialog Body Style is at y 173, Table Style at 237, a new style at 253.
#   body18     Body Style made 18 points
#   table18    Table Style made 18 points, its Size box checked
#   bodyless   Body Style made 9 points with a line spacing of 8: the header too?
#   newstyle   the insertion point in B2, a new paragraph style of 18 points
#   delstyle   the same, then that style deleted
#   newchar    B2 selected, a new character style: Bold; then Body Style 18 points
#   undobody   Body Style made 18 points, Undo
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/ST9
SHARED=$LAB/shared/ST9
SOURCES=$LAB/sources/ST9
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.4; m shot "ST9-$name${1:+-$1}" > /dev/null; }
size() { m menu 293 9 330 "$1"; sleep 0.4; }            # 31: 9 points, 91: 18
ok() { shot dialog; m key Return; sleep 1.5; }
list() { m key shift+alt+e; sleep 1.5; m click 300 "$1"; sleep 0.5; shot list; }
edit() { list "$1"; m click 396 352; sleep 1.5; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:ST9:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  unset M_LOG
  shot
  "$H/savedoc" "ST9 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$SOURCES/table3.log"
"$HERE/target/release/examples/wnreplay" "$SOURCES/table3.log" "$SOURCES/table3"
ABOVE='m click 300 72'
LESS='for i in 1 2 3 4 5 6 7 8; do m click 356 53; sleep 0.3; done'
variant body18 "$ABOVE" 'edit 173; size 91; ok'
variant table18 "$ABOVE" 'edit 237; m click 238 314; sleep 0.4; size 91; ok'
variant bodyless "$ABOVE" 'edit 173; size 31; eval "$LESS"; ok'
variant newstyle 'm click 330 112' 'm key shift+alt+y; sleep 1.5; size 91; ok'
variant delstyle 'm click 330 112' 'm key shift+alt+y; sleep 1.5; size 91; ok' 'list 253; m click 324 352; sleep 1.5'
variant newchar 'm dclick 310 112' 'm submenu 200 9 240 139 410 139; sleep 1.5; m menu 336 9 380 91; ok' 'edit 173; size 91; ok'
variant undobody "$ABOVE" 'edit 173; size 91; ok' 'm key alt+z; sleep 0.5'
"$H/wn" stop > /dev/null
