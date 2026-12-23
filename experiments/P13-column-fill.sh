#!/bin/bash
# P13: how columns on one page are evened out. In P12, three columns of 100 one-line
# paragraphs printed 39, 39 and 22 lines; the third column's stretch ran to its grid line
# (645 points), and the first two, 624 points of lines, were printed 645 tall: their last 21
# lines one point further apart each. Variants written by WriteThen's writer with Number of
# Columns (and Page Wrap Factor) set in the file, "Line 001" … in Geneva 12 unless said:
#   c2n50    2 columns, 50 lines: the first column 14 points shorter than the second's stretch
#   c2n60    2 columns, 60 lines: the same
#   c3n100   3 columns, 100 lines: P12's lines3 from the file
#   c2w6n50  2 columns, Page Wrap Factor 6, 50 lines: 18 points short
#   c2s24    2 columns, 30 lines of Geneva 24: 30 points short over 22 lines
#   c2n200   2 columns, 200 lines: on the second page the second column is the shorter
# Each is opened in a fresh WriteNow, photographed at the top (P13-<variant>, after ten clicks
# on the scroll bar's up arrow) and printed to PostScript ($WRITETHEN_LAB/docs/P13/<v>.ps).
# Nothing is saved. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P13
SHARED=$LAB/shared/P13
SOURCES=$LAB/sources/P13
m() { "$H/m" "$@"; }
UP="621 69"

VARIANTS=${*:-c2n50 c2n60 c3n100 c2w6n50 c2s24 c2n200}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for v in $VARIANTS; do
  case $v in
    c2n50) n=50; opts="--columns 2";;
    c2n60) n=60; opts="--columns 2";;
    c3n100) n=100; opts="--columns 3";;
    c2w6n50) n=50; opts="--columns 2 --wrap 6";;
    c2s24) n=30; opts="--columns 2 --size 24";;
    c2n200) n=200; opts="--columns 2";;
  esac
  "$PY" -c "
import sys; open(sys.argv[1], 'w').write('\n'.join('Line %03d' % i for i in range(1, int(sys.argv[2]) + 1)))" \
    "$SOURCES/$v.txt" "$n"
  # shellcheck disable=SC2086
  "$HERE/target/release/examples/wnrewrite" $opts "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
  printf 'nX^2nX^n\001\000' > "$SOURCES/.finf/$v"; head -c 22 /dev/zero >> "$SOURCES/.finf/$v"
done

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P13:$v"
  sleep 3
  for _ in $(seq 1 10); do m click $UP; sleep 0.4; done
  m move 790 590; sleep 0.3; m shot "P13-$v" > /dev/null
  if "$H/printps" "P13 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
