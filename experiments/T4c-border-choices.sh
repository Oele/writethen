#!/bin/bash
# T4c: more of the table palette's Borders dialog (tool 9, at 471,297; T4, T4b): which marks it
# shows for other choices of cells, the middle marks, lines that differ, a table just
# inserted, and Undo. In a 3 by 3 table that WriteThen makes and WriteNow opens (as T3e, T4),
# but for "fresh"; after a fresh boot; each variant logged (docs/T4c/<v>.log), photographed
# after each step (T4c-<v>-<step>) and at the end after a click far below the text
# (T4c-<v>), and saved (<v>.wn). Styles as in T4b (1 None … 6 dotted). Cell middles: A 120,
# B 300, C 420 across, rows 91, 112, 133 down. Cancel at 396,322, OK at 468,322.
#   nine       a drag from A1 to C3, tool 9, the thick line (4), OK
#   row        a drag from A2 to C2, tool 9, the thick line, OK
#   middle     a drag from A1 to B2, tool 9, a click on the picture's middle vertical line
#              (381,210), the thick line, OK
#   mixed      B2, tool 9, the top mark hollow, the thick line, OK; then a drag from A1 to B2,
#              tool 9, OK
#   again      B2, tool 9, the thick line, OK; tool 9 again, the double line (5), Cancel
#   two        B2, tool 9, the thick line, then the top mark hollow, the dotted line (6), OK
#   fresh      a new document, Insert Table 3 by 3, a click in B2, tool 9, the thick line, OK
#   undo       B2, tool 9, the thick line, OK; the Edit menu photographed; Undo (Cmd-Z)
#   neighbour  B2, tool 9, the thick line, OK; A2, tool 9, None (1), OK
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4c
SHARED=$LAB/shared/T4c
SOURCES=$LAB/sources/T4c
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4c-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  if [ "$name" = fresh ]; then
    m new
  else
    # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
    cp "$SOURCES/table3" "$SHARED/table3"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
    "$H/opendoc" "Unix:T4c:table3" > /dev/null; sleep 2
  fi
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4c-$name" > /dev/null
  "$H/savedoc" "T4c $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
INSERT='m key alt+shift+t; sleep 1.5; m dclick 368 331; sleep 0.3; m type 3; m key Tab; m type 3; sleep 0.3; m key Return; sleep 2'
{
  printf 'key\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\n'
} > "$SOURCES/table3.log"
"$HERE/target/release/examples/wnreplay" "$SOURCES/table3.log" "$SOURCES/table3"
B2='m click 300 112'
TOOL='m click 471 297; sleep 1.5'
OK='m click 468 322; sleep 1'
variant nine 'm drag 120 91 420 133' "$TOOL" 'step dialog' 'style 4' 'step styled' "$OK"
variant row 'm drag 120 112 420 112' "$TOOL" 'step dialog' 'style 4' 'step styled' "$OK"
variant middle 'm drag 120 91 300 112' "$TOOL" 'm click 381 210' 'step clicked' 'style 4' 'step styled' "$OK"
variant mixed "$B2" "$TOOL" 'm click 381 195' 'style 4' "$OK" 'm drag 120 91 300 112' "$TOOL" 'step dialog' "$OK"
variant again "$B2" "$TOOL" 'style 4' "$OK" "$TOOL" 'step dialog' 'style 5' 'step styled' 'm click 396 322' 'sleep 1'
variant two "$B2" "$TOOL" 'style 4' 'm click 381 195' 'style 6' 'step styled' "$OK"
variant fresh "$INSERT" "$B2" "$TOOL" 'step dialog' 'style 4' 'step styled' "$OK"
variant undo "$B2" "$TOOL" 'style 4' "$OK" 'step ok' 'm hold 97 9 T4c-undo-menu > /dev/null' 'm key alt+z' 'sleep 1' 'step undone'
variant neighbour "$B2" "$TOOL" 'style 4' "$OK" 'step ok' 'm click 120 112' "$TOOL" 'step dialog' 'style 1' "$OK"
"$H/wn" stop > /dev/null
