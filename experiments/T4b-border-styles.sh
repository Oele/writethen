#!/bin/bash
# T4b: line styles in the table palette's Borders dialog (tool 9, at 471,297). T4 found that
# a click near an edge of the dialog's picture of the chosen cells turns that edge's mark from
# solid to hollow or back (hollow: the edge does not take the style, as s1 showed; the outer
# edges start solid) and that the button showing lines (483,229) pops
# up six styles, 16 pixels apart from y 222: None, Hairline, a line, a thick line, a double
# line, a dotted line. In a 3 by 3 table that WriteThen makes and WriteNow opens (as T3e and
# T4), after a fresh boot; each variant logged (docs/T4b/<v>.log), photographed after each
# step (T4b-<v>-<step>) and at the end after a click far below the text (T4b-<v>), and saved
# (<v>.wn). OK at 468,322. Cell middles: A 120, B 300, C 420 across, rows 91, 112, 133 down.
#   s1 … s6    B2, tool 9, the top edge's mark made hollow (381,195), style 1 to 6, then OK
#   nosel      B2, tool 9, the marks as they are (all solid), the thick line (4), then OK
#   all        B2, tool 9, all four marks made hollow (top 381,195; left 321,238; bottom
#              381,283; right 443,238), the double line (5), then OK
#   fournone   a drag from A1 to B2, tool 9 (its middle marks are hollow from the start),
#              None (1), then OK
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4b
SHARED=$LAB/shared/T4b
SOURCES=$LAB/sources/T4b
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4b-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T4b:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4b-$name" > /dev/null
  "$H/savedoc" "T4b $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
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
for k in 1 2 3 4 5 6; do
  variant s$k "$DIALOG" 'm click 381 195' "style $k" "step styled" "$OK"
done
variant nosel "$DIALOG" 'style 4' 'step styled' "$OK"
variant all "$DIALOG" 'm click 381 195' 'm click 321 238' 'm click 381 283' 'm click 443 238' 'step chosen' 'style 5' 'step styled' "$OK"
variant fournone 'm drag 120 91 300 112' 'm click 471 297' 'sleep 1.5' 'step dialog' 'style 1' 'step styled' "$OK"
"$H/wn" stop > /dev/null
