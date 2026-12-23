#!/bin/bash
# T9: Format ▸ Table to Text. In documents that WriteThen makes and WriteNow opens (T5's: a
# table of A1 to C3 between "above" and "below"), each variant after a fresh boot, logged
# (docs/T9/<v>.log), photographed (T9-<v>, T9-<v>-menu with the Format menu held open before
# the command, T9-<v>-after right after it) and saved (<v>.wn).
#   cell       a click in B2, Table to Text
#   pair       a drag from A1 to B1, Table to Text
#   across     a drag from "above" to "below", Table to Text (or is it dimmed?)
#   text       a click in "above": is it dimmed?
#   undo       as cell, then the Edit menu (T9-undo-edit) and Undo
#   lines      Return typed in A1 after its text ("A1", "q"), then Table to Text
#   blank      A2's text deleted, then Table to Text
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T9
SHARED=$LAB/shared/T9
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T9-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # Copied in for each variant (T3e: a file opened was gone after a Save As elsewhere).
  cp "$LAB/sources/T9/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T9:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T9-$name" > /dev/null
  "$H/savedoc" "T9 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T9"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T9/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T9/table3.log" "$LAB/sources/T9/table3"
TOTEXT='m hold 139 9 "T9-$name-menu" > /dev/null; sleep 0.5; m menu 139 9 170 107; sleep 1.5; step after'
variant cell 'm click 300 112' "$TOTEXT"
variant pair 'm drag 120 91 300 91' "$TOTEXT"
variant across 'm drag 74 72 300 160' "$TOTEXT"
variant text 'm click 90 72' "$TOTEXT"
variant undo 'm click 300 112' "$TOTEXT" 'm hold 90 9 T9-undo-edit > /dev/null' 'm key alt+z'
variant lines 'm click 200 91' 'm key Return' 'm type q' "$TOTEXT"
variant blank 'm click 200 112' 'm key BackSpace' 'm key BackSpace' "$TOTEXT"
"$H/wn" stop > /dev/null
