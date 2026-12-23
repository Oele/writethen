#!/bin/bash
# T4: the table palette's Borders dialog (tool 9, at 471,297). In a 3 by 3 table that WriteThen
# makes and WriteNow opens (as T3e, where the tools act on the chosen cells), after a fresh
# boot; each variant logged (docs/T4/<v>.log), photographed after each step (T4-<v>-<step>)
# and at the end after a click far below the text (T4-<v>), and saved (<v>.wn). T3b showed the
# dialog: "Borders:", ▼ marks at x 321 and 442 above, ▶ marks at y 195 and 282 at the left,
# a sample of text between them, a button showing lines at 468-498, 214-244, Cancel at
# 396,322 and OK at 468,322. Cell middles as in T3c: A 120, B 300, C 420 across, rows 91,
# 112, 133 down.
#   open       B2, tool 9, then OK
#   top        B2, tool 9, a click on the top edge (381,195), then OK
#   left       B2, tool 9, a click on the left edge (321,238), then OK
#   inside     B2, tool 9, a click in the middle (381,238), then OK
#   twice      B2, tool 9, two clicks on the top edge, then OK
#   cancel     B2, tool 9, a click on the top edge, then Cancel
#   button     B2, tool 9, the line button pressed and photographed, released, then OK
#   four       a drag from A1 to B2, tool 9, then OK
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4
SHARED=$LAB/shared/T4
SOURCES=$LAB/sources/T4
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T4:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4-$name" > /dev/null
  "$H/savedoc" "T4 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'key\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\n'
} > "$SOURCES/table3.log"
"$HERE/target/release/examples/wnreplay" "$SOURCES/table3.log" "$SOURCES/table3"
DIALOG='m click 300 112; m click 471 297; sleep 1.5; step dialog'
OK='m click 468 322; sleep 1; step ok'
variant open "$DIALOG" "$OK"
variant top "$DIALOG" 'm click 381 195' 'step clicked' "$OK"
variant left "$DIALOG" 'm click 321 238' 'step clicked' "$OK"
variant inside "$DIALOG" 'm click 381 238' 'step clicked' "$OK"
variant twice "$DIALOG" 'm click 381 195' 'step clicked' 'm click 381 195' 'step again' "$OK"
variant cancel "$DIALOG" 'm click 381 195' 'step clicked' 'm click 396 322' 'sleep 1' 'step cancelled'
variant button "$DIALOG" 'm popup 483 229 T4-button-pressed' 'sleep 0.5' 'step released' "$OK"
variant four 'm drag 120 91 300 112' 'm click 471 297' 'sleep 1.5' 'step dialog' "$OK"
"$H/wn" stop > /dev/null
