#!/bin/bash
# T4g: which edges the Borders dialog's outer marks are with several cells chosen. T4b fournone,
# T4c row and middle and T4d corner (four cells, or a whole row of three): the table's own;
# T4d pair and column (two cells): those of the two cells, and the cells next to them change
# along. Is it the number of cells, or whether they reach across the table? In tables that
# WriteThen makes and WriteNow opens (as T4), 4 by 4 or 2 by 2, each cell holding its name;
# after a fresh boot; each variant logged (docs/T4g/<v>.log), photographed with the style
# chosen (T4g-<v>-styled) and at the end (T4g-<v>), and saved (<v>.wn). Always tool 9, None on
# the outer edges, OK, but for "upright".
#   three     4 by 4, a drag from A1 to C1
#   down      4 by 4, a drag from B1 to B3
#   inner     4 by 4, a drag from B2 to C3
#   six       4 by 4, a drag from A1 to C2
#   pair      4 by 4, a drag from B2 to C2
#   upright   4 by 4, a drag from B2 to C2, a click on the picture's middle vertical line
#             (381,210), the thick line
#   row2      2 by 2, a drag from A1 to B1: two cells and a whole row
#   column2   2 by 2, a drag from B1 to B2: two cells and a whole column
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4g
SHARED=$LAB/shared/T4g
SOURCES=$LAB/sources/T4g
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4g-$name-$1" > /dev/null; }
style() { m pick 483 229 530 $((222 + 16 * ($1 - 1))); sleep 1; }
ONLY=" $* "
variant() {   # NAME SIZE STEP...
  local c size; name=$1; size=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/table$size" "$SHARED/table"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table"; head -c 22 /dev/zero >> "$SHARED/.finf/table"
  "$H/opendoc" "Unix:T4g:table" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4g-$name" > /dev/null
  "$H/savedoc" "T4g $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
for size in 2 4; do
  {
    printf 'key\talt+shift+t\ndclick\t368 331\ntype\t%s\nkey\tTab\ntype\t%s\nkey\tReturn\n' $size $size
    first=1
    for row in $(seq $size); do for column in $(printf 'A B C D' | cut -d' ' -f1-$size); do
      [ $first = 1 ] || printf 'key\tTab\n'
      first=0; printf 'type\t%s%s\n' "$column" "$row"
    done; done
    printf 'click\t300 560\n'
  } > "$SOURCES/table$size.log"
  "$HERE/target/release/examples/wnreplay" "$SOURCES/table$size.log" "$SOURCES/table$size"
done
TOOL='m click 471 297; sleep 1.5'
OK='m click 468 322; sleep 1'
NONE="$TOOL; style 1; step styled; $OK"
variant three 4 'm drag 130 91 363 91' "$NONE"
variant down 4 'm drag 247 91 247 133' "$NONE"
variant inner 4 'm drag 247 112 363 133' "$NONE"
variant six 4 'm drag 130 91 363 112' "$NONE"
variant pair 4 'm drag 247 112 363 112' "$NONE"
variant upright 4 'm drag 247 112 363 112' "$TOOL" 'm click 381 210' 'style 4' 'step styled' "$OK"
variant row2 2 'm drag 190 91 400 91' "$NONE"
variant column2 2 'm drag 400 91 400 112' "$NONE"
"$H/wn" stop > /dev/null
