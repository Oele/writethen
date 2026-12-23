#!/bin/bash
# T4e: each line style on the lines inside a table, through the middle marks of the Borders
# dialog (T4c middle: with several cells chosen the outer marks are the table's own edges and
# the middle ones every other line of the chosen cells; the thick line was saved there as 131,
# not 3). In a 3 by 3 table that WriteThen makes and WriteNow opens (as T4), after a fresh
# boot: a drag from A1 to B2, tool 9, the middle marks turned solid (the upright one with a
# click at 381,210, the level one at 350,238), a style, OK. Each variant logged
# (docs/T4e/<v>.log), photographed with the marks turned, after the style and at the end
# (T4e-<v>-marks, -styled, T4e-<v>), and saved (<v>.wn).
#   in1 … in6  the styles as in T4b: 1 None, 2 Hairline, 3 a line, 4 thick, 5 double, 6 dotted
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T4e
SHARED=$LAB/shared/T4e
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T4e-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT" "$SHARED/.finf"
for s in 1 2 3 4 5 6; do
  name=in$s
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then continue; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T4c/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T4e:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m drag 120 91 300 112; sleep 0.5
  m click 471 297; sleep 1.5
  m click 381 210; sleep 0.5
  m click 350 238; sleep 0.5
  step marks
  m pick 483 229 530 $((222 + 16 * (s - 1))); sleep 1
  step styled
  m click 468 322; sleep 1
  m click 300 560; sleep 0.5
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T4e-$name" > /dev/null
  "$H/savedoc" "T4e $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
done
"$H/wn" stop > /dev/null
