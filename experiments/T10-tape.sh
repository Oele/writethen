#!/bin/bash
# T10: the table palette's tool 7, a roll of tape, which is dimmed with one cell chosen but not
# with several (T8 first). In documents that WriteThen makes and WriteNow opens (T5's: a table
# of A1 to C3 between "above" and "below"), each variant after a fresh boot, logged
# (docs/T10/<v>.log), photographed (T10-<v>-chosen before the tool, T10-<v>) and saved
# (<v>.wn):
#   pair       a drag from A1 to B1, tool 7
#   column     a drag from A1 to A2, tool 7
#   four       a drag from A1 to B2, tool 7
#   row        a drag from A2 to C2, tool 7
#   nine       a drag from A1 to C3, tool 7
#   undo       as pair, then the Edit menu (T10-undo-menu) and Undo
#   type       as pair, then "z" typed at once
#   cut6       as pair, a click in the joined cell, tool 6
#   add        as pair, a click in C1, tool 1 or its alert, Return, tool 2
#   blank      A1's text deleted, a drag from A1 to B1, tool 7: an empty paragraph, or not?
#   filled     B1 dark red (tool 8) and in thick lines, a drag from A1 to B1, tool 7
#   cells      as pair, then a drag from the joined cell to B2: which cells are chosen?
#   fresh      in a new document a new table, 3 by 2, A1 and B1 typed, a drag over them, tool 7
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T10
SHARED=$LAB/shared/T10
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T10-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  if [ "$name" != fresh ]; then
    m close
    # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
    cp "$LAB/sources/T10/table3" "$SHARED/table3"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
    "$H/opendoc" "Unix:T10:table3" > /dev/null; sleep 2
  fi
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T10-$name" > /dev/null
  "$H/savedoc" "T10 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T10"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T10/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T10/table3.log" "$LAB/sources/T10/table3"
TAPE='step chosen; m click 471 245; sleep 1'
variant pair 'm drag 120 91 300 91' "$TAPE"
variant column 'm drag 120 91 120 112' "$TAPE"
variant four 'm drag 120 91 300 112' "$TAPE"
variant row 'm drag 120 112 420 112' "$TAPE"
variant nine 'm drag 120 91 420 133' "$TAPE"
variant undo 'm drag 120 91 300 91' "$TAPE" 'm hold 90 9 T10-undo-menu > /dev/null' 'm key alt+z'
variant type 'm drag 120 91 300 91' "$TAPE" 'm type z'
variant cut6 'm drag 120 91 300 91' "$TAPE" 'm click 280 91' 'm click 471 219; sleep 1'
variant add 'm drag 120 91 300 91' "$TAPE" 'm click 420 91' 'm click 471 89; sleep 1.5; step add; m key Return; sleep 1' 'm click 471 115; sleep 1'
variant blank 'm click 200 91' 'm key BackSpace' 'm key BackSpace' 'm drag 120 91 300 91' "$TAPE"
variant filled 'm click 300 91' 'm pick 471 271 489 278; sleep 1' 'm click 471 297; sleep 1.5; style 4; m click 468 322; sleep 1' 'm drag 120 91 300 91' "$TAPE"
variant cells 'm drag 120 91 300 91' "$TAPE" 'm drag 120 91 300 122' 'step after'
variant fresh 'm key alt+shift+t; sleep 1; m dclick 368 331; m type 3; m key Tab; m type 2; m key Return; sleep 1' 'm type A1' 'm key Tab' 'm type B1' 'm drag 120 75 300 75' "$TAPE"
"$H/wn" stop > /dev/null
