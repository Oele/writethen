#!/bin/bash
# T8: adding columns to a table narrower than the column (T3's tables were as wide as it, and
# tool 1 gave an alert), and typing after rows were added. In documents that WriteThen makes
# and WriteNow opens: a table of A1 to C3 as T5's, two of whose columns ("one") or one of them
# ("two") the core's tool 3 took out: 156 and 311 points wide in a column of 468. Each variant
# after a fresh boot, logged (docs/T8/<v>.log), photographed (T8-<v>) and saved (<v>.wn).
#   first      "two": a click in the first column's second cell, tool 1
#   second     "two": the same in the second column
#   whole      "one": a click in its first cell, one in its second, tool 1 (the whole table: T4h)
#   three      "two", whole likewise: 621 points would not fit
#   again      "one": a click in its first cell, tool 1, tool 1
#   undo       "two": a click in the first column, tool 1, the Edit menu, Undo
#   addtype    "two": a click in the first column's second cell, tool 2, "z" typed
#   bold       "two": a drag over the first row, Bold: do both cells become bold?
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T8
SHARED=$LAB/shared/T8
SOURCES=$LAB/sources/T8
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() {
  local c source; name=$1 source=$2; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$SOURCES/$source" "$SHARED/$source"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$source"
  head -c 22 /dev/zero >> "$SHARED/.finf/$source"
  "$H/opendoc" "Unix:T8:$source" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T8-$name" > /dev/null
  "$H/savedoc" "T8 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$SOURCES/three.log"
"$HERE/target/release/examples/wnreplay" "$SOURCES/three.log" "$SOURCES/three"
# Tool 3 in the table opened, C1 clicked; then again in what that leaves, B1 clicked.
printf 'click\t420 91\nclick\t471 141\n' > "$SOURCES/two.log"
printf 'click\t300 91\nclick\t471 141\n' > "$SOURCES/one.log"
"$HERE/target/release/examples/wnreplay" --open "$SOURCES/three" "$SOURCES/two.log" "$SOURCES/two"
"$HERE/target/release/examples/wnreplay" --open "$SOURCES/two" "$SOURCES/one.log" "$SOURCES/one"
A1='m click 120 91'
A2='m click 120 112'
B2='m click 300 112'
ADD='m click 471 89; sleep 1'
variant first two "$A2" "$ADD"
variant second two "$B2" "$ADD"
variant whole one "$A1" "$A2" "$ADD"
variant three two "$A1" "$A2" "$ADD"
variant again one "$A1" "$ADD" "$ADD"
variant undo two "$A2" "$ADD" 'm hold 97 9 "T8-$name-menu" > /dev/null' 'm key alt+z'
variant addtype two "$A2" 'm click 471 115; sleep 1' 'm type z'
variant bold two 'm drag 120 91 300 91' 'm key alt+b'
"$H/wn" stop > /dev/null
