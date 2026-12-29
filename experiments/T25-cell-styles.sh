#!/bin/bash
# T25: character styles and the commands of styles with several cells of a table chosen. In T12's document (a
# table of A1 to C3 between "above" and "below") a drag from A1 to B2, then, each variant after a fresh boot,
# logged (docs/T25/<v>.log), photographed (T25-<v>) and saved (<v>.wn):
#   charnew     Character Styles ▸ New…, Bold, OK
#   charapply   "above" in a new bold character style first; that style for the chosen cells
#   charnone    the same, and No Character Style after it
#   charremove  Italic, and Character Styles ▸ Remove
#   pararemove  Italic, and Paragraph Styles ▸ Remove
#   adding      Italic, and Add to Style
# and with A1 centred and B2 in Character Style-1, bold, before a drag from A1 to B2 (fwd) or from B2 to A1 (back):
#   copyfwd, copyback    Copy Ruler, and Paste Ruler in "below"
#   lookfwd, lookback    Copy Font-Size-Style, and Paste Font-Size-Style on "below"
#   rulerword, cellword, rulercell    a double click on a word, and X typed
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T25
SHARED=$LAB/shared/T25
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "T25-$name-$1" > /dev/null; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close
  cp "$LAB/sources/T25/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T25:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T25-$name" > /dev/null
  "$H/savedoc" "T25 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf" "$LAB/sources/T25"
(cd "$HERE/core" && cargo build -q --release --example wnreplay)
{
  printf 'type\tabove\nkey\talt+shift+t\ndclick\t368 331\ntype\t3\nkey\tTab\ntype\t3\nkey\tReturn\n'
  for cell in A1 B1 C1 A2 B2 C2 A3 B3; do printf 'type\t%s\nkey\tTab\n' "$cell"; done
  printf 'type\tC3\nclick\t300 560\ntype\tbelow\n'
} > "$LAB/sources/T25/table3.log"
"$HERE/target/release/examples/wnreplay" "$LAB/sources/T25/table3.log" "$LAB/sources/T25/table3"
FOUR='m drag 120 91 300 112'
NEW='cstyle 139; sleep 1; m key alt+b; sleep 0.5; m key Return; sleep 1.5'
variant charnew "$FOUR" "$NEW" 'step style'
variant charapply 'm dclick 90 72' "$NEW" "$FOUR" 'step chosen' 'cstyle 203'
variant charnone 'm dclick 90 72' "$NEW" "$FOUR" 'cstyle 203' 'cstyle 187'
variant charremove "$FOUR" 'm key alt+i' 'step italic' 'cstyle 155'
variant pararemove "$FOUR" 'm key alt+i' 'pstyle 139'
variant adding "$FOUR" 'm key alt+i' 'm key alt+shift+z; sleep 1'
BOTH="m click 100 91; sleep 0.5; m click 100 36; sleep 0.8; m click 139 53; sleep 0.8; m click 243 112; sleep 1.5; m dclick 243 112; sleep 0.5; $NEW; step both"
BACK='m drag 300 112 120 91'
for way in fwd back; do
  drag=$FOUR; [ "$way" = fwd ] || drag=$BACK
  variant "copy$way" "$BOTH" "$drag" 'step chosen' 'm key alt+1' 'm click 300 560' 'm key alt+2; sleep 0.8'
  variant "look$way" "$BOTH" "$drag" 'step chosen' 'm key alt+3' 'm dclick 90 153' 'm key alt+4; sleep 0.8'
done
# A double click on a word while the ruler is active, and one in another cell than that of the insertion point.
variant rulerword 'm click 100 71' 'm click 100 36; sleep 0.8' 'm dclick 90 153; sleep 0.5' 'm type X'
variant cellword 'm click 100 91; sleep 1.5' 'm dclick 243 112; sleep 0.5' 'm type X'
variant rulercell 'm click 100 91; sleep 1.5' 'm click 100 36; sleep 0.8' 'm dclick 243 112; sleep 0.5' 'm type X'
"$H/wn" stop > /dev/null
