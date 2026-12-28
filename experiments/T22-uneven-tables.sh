#!/bin/bash
# T22: rows and columns deleted, or added, where the cells' lines do not meet, so that a cell begins above and
# ends in the rows that go, or begins in them and ends below; and a style's margins in columns of a width that
# is no whole number of points.
#
# Each variant starts from a fresh boot with the 3 by 3 table of T15, opened: "above", A1 to C3, "below"; rows
# 21 points high, columns 155 wide. Log, document and screenshots (T22-<variant>.png, -before) as in the other
# experiments.
#   mid…    C1 to C3 joined and cut with tool 5, so that its line is half way down B2: tool 4 with the upper half,
#           with B2 and with the lower half chosen; midadd: tool 2 with B2
#   pair…   A1 and A2 joined, and B2 and B3: tool 4 with the first, the second; pairadd: tool 2 with the first
#   grown…  B2 with four lines, A2 cut, its upper half with three lines, then C2 cut: tool 4 with A2's upper and
#           lower half, C2's upper and lower half
#   wide…   A1 to C1 joined and cut with tool 6, its line half way across B2: tool 3 with the left half, with B2
#           and with the right half; wideadd: the third column deleted, A1 and B1 joined and cut into four, tool 1
#           with the middle two
#   across… A1 and B1 joined, and B2 and C2: tool 3 with the first, the second
#   half    B2 cut with tool 6, its left half cut again: tool 3 with its second quarter
#   overwide  A2 to C2 joined: a drag from A1 to A3, over it; Copy, a click below the table, Paste
#   overtall  B1 to B3 joined: a drag from A1 to C1, over it; the same
#   overjoin  overwide's cells chosen, then tool 7
#   body4, body5  the style C (margins of 144 points) in columns of 148.75 points, B (72) in columns of 122.4
#   columns4      200 lines in four columns of 148.75 points: where each column begins
# Give variant names as arguments to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T22
SHARED=$LAB/shared/T22
SOURCES=$LAB/sources/T22
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T22-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$source" "$SHARED/$source"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$source"; head -c 22 /dev/zero >> "$SHARED/.finf/$source"
  "$H/opendoc" "Unix:T22:$source" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  step after
  "$H/savedoc" "T22 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
if [ ! -f "$SOURCES/columns4" ]; then
  (cd "$HERE/core" && cargo build -q --release --example wnreplay --example wnrewrite)
  {
    printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
    for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
    printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
  } > "$SOURCES/table3.log"
  "$HERE/target/release/examples/wnreplay" "$SOURCES/table3.log" "$SOURCES/table3"
  for paper in "body4 4 11900 16840" "body5 5 12240 15840"; do
    read -r doc columns width height <<< "$paper"
    {
      printf '{\\rtf1\\mac\\deff0\\paperw%d\\paperh%d{\\fonttbl{\\f0 Geneva;}}\\margl1440\\margr1440' "$width" "$height"
      printf '{\\stylesheet{\\f0\\fs24 Normal;}'
      printf '{\\s1\\li-720\\fi0\\ri-720\\f0\\fs24 A;}{\\s2\\li0\\fi0\\ri0\\f0\\fs24 B;}{\\s3\\li1440\\fi0\\ri1440\\f0\\fs24 C;}}'
      printf '\\pard\\s1\\li-720\\fi0\\ri-720\\f0\\fs24 ab cd ef gh\\par below}'
    } > "$SOURCES/$doc.rtf"
    "$HERE/target/release/examples/wnrewrite" --columns "$columns" "$SOURCES/$doc.rtf" "$SOURCES/$doc"
  done
  {
    printf '{\\rtf1\\mac\\deff0\\paperw11900\\paperh16840{\\fonttbl{\\f0 Geneva;}}\\margl1440\\margr1440'
    printf '\\pard\\li-720\\fi0\\ri-720\\f0\\fs24 '
    printf 'line %d\\par ' {1..200}; printf 'end}'
  } > "$SOURCES/columns4.rtf"
  "$HERE/target/release/examples/wnrewrite" --columns 4 "$SOURCES/columns4.rtf" "$SOURCES/columns4"
fi
tool() { m click 471 $(( 89 + 26 * ($1 - 1) )); sleep 1.2; }
MID=('m drag 420 91 420 133' 'tool 7' 'step joined' 'm type z' 'step typed' 'tool 5')
PAIR=('m drag 120 91 120 112' 'tool 7' 'm type z' 'm drag 300 112 300 133' 'tool 7' 'm type y')
WIDE=('m drag 120 91 420 91' 'tool 7' 'm type z' 'tool 6')
ACROSS=('m drag 120 91 300 91' 'tool 7' 'm type z' 'm drag 300 112 420 112' 'tool 7' 'm type y')
GROWN=('m click 300 112' 'for i in 1 2 3; do m key Return; done; m type more' 'm click 120 112' 'tool 5'
  'm key Return Return; m type x' 'm click 420 112' 'tool 5')
variant midupper table3 "${MID[@]}" 'm click 420 90' 'step before' 'tool 4'
variant midmiddle table3 "${MID[@]}" 'm click 300 112' 'step before' 'tool 4'
variant midlower table3 "${MID[@]}" 'm click 420 135' 'step before' 'tool 4'
variant midadd table3 "${MID[@]}" 'm click 300 112' 'step before' 'tool 2'
variant pairfirst table3 "${PAIR[@]}" 'm click 120 91' 'step before' 'tool 4'
variant pairsecond table3 "${PAIR[@]}" 'm click 300 118' 'step before' 'tool 4'
variant pairadd table3 "${PAIR[@]}" 'm click 120 91' 'step before' 'tool 2'
variant grownupper table3 "${GROWN[@]}" 'm click 120 112' 'step before' 'tool 4'
variant grownlower table3 "${GROWN[@]}" 'm click 120 185' 'step before' 'tool 4'
variant grownright table3 "${GROWN[@]}" 'm click 420 112' 'step before' 'tool 4'
variant grownend table3 "${GROWN[@]}" 'm click 420 185' 'step before' 'tool 4'
variant wideleft table3 "${WIDE[@]}" 'm click 120 91' 'step before' 'tool 3'
variant widemiddle table3 "${WIDE[@]}" 'm click 300 112' 'step before' 'tool 3'
variant wideright table3 "${WIDE[@]}" 'm click 500 91' 'step before' 'tool 3'
variant wideadd table3 'm click 420 91' 'tool 3' 'm drag 120 91 300 91' 'tool 7' 'm type z' 'tool 6' 'tool 6' \
  'm drag 190 91 260 91' 'step before' 'tool 1'
variant acrossfirst table3 "${ACROSS[@]}" 'm click 120 91' 'step before' 'tool 3'
variant acrosssecond table3 "${ACROSS[@]}" 'm click 300 112' 'step before' 'tool 3'
variant half table3 'm click 300 112' 'tool 6' 'm click 240 112' 'tool 6' 'm click 285 112' 'step before' 'tool 3'
variant body4 body4 'm click 40 72' 'm submenu 200 9 240 123 400 219; sleep 1'
variant body5 body5 'm click 40 72' 'm submenu 200 9 240 123 400 203; sleep 1'
variant columns4 columns4 'm click 40 72'
COPY=('step chosen' 'm key alt+c' 'm click 300 560' 'm key alt+v')
variant overwide table3 'm drag 120 112 420 112' 'tool 7' 'm type z' 'm drag 120 91 120 133' "${COPY[@]}"
variant overtall table3 'm drag 300 91 300 133' 'tool 7' 'm type z' 'm drag 120 91 420 91' "${COPY[@]}"
variant overjoin table3 'm drag 120 112 420 112' 'tool 7' 'm type z' 'm drag 120 91 120 133' 'step chosen' 'tool 7'
"$H/wn" stop > /dev/null
