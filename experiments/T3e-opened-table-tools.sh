#!/bin/bash
# T3e: the table palette's tools in a table WriteNow opened rather than made. In tables made
# with Insert Table the row, column and scissors tools acted on the whole table whatever was
# chosen (T3c), perhaps because Insert Table leaves every cell chosen in a way clicks do not
# undo. Here WriteThen makes the document (core/examples/wnreplay from a log: Insert Table, 3
# by 3, the first format, the cells holding their names), WriteNow opens it after a fresh
# boot (harness/opendoc), and each variant is logged (docs/T3e/<v>.log), photographed after
# opening (T3e-<v>-opened) and after the tool (T3e-<v>-tool), and at the end after a click
# far below the text (T3e-<v>), and saved (<v>.wn). An alert is left up (then nothing is
# saved). Cell middles as in T3c: A 120, B 300, C 420 across, rows 91, 112, 133 down.
#   addrow     a click in B2, tool 2 (add rows)
#   delrow     a click in B2, tool 4 (remove rows)
#   delcol     a click in B2, tool 3 (remove columns)
#   cuth       a click in B2, tool 5
#   cutv       a click in B2, tool 6
#   selrow     a drag from A2 to C2, tool 4
#   fill4      a drag from A1 to B2, then tool 8's first swatch of the second row
#   opened     nothing: the document as it opens
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T3e
SHARED=$LAB/shared/T3e
SOURCES=$LAB/sources/T3e
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T3e-$name-$1" > /dev/null; }
tool() { m click 471 $((89 + 26 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant: after the first variant's Save As the file was gone from the
  # shared volume.
  cp "$SOURCES/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T3e:table3" > /dev/null; sleep 2
  step opened
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T3e-$name" > /dev/null
  "$H/savedoc" "T3e $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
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
B2='m click 300 112'
variant opened
variant addrow "$B2" 'tool 2' 'step tool'
variant delrow "$B2" 'tool 4' 'step tool'
variant delcol "$B2" 'tool 3' 'step tool'
variant cuth "$B2" 'tool 5' 'step tool'
variant cutv "$B2" 'tool 6' 'step tool'
variant selrow 'm drag 120 112 420 112' 'step selected' 'tool 4' 'step tool'
variant fill4 'm drag 120 91 300 112' 'step selected' 'm pick 471 271 489 278' 'sleep 1' 'step tool'
"$H/wn" stop > /dev/null
