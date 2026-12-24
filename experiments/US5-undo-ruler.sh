#!/bin/bash
# US5: Undo of what is typed while the ruler is in front, brought there by Command-R or a click on it
# (US1 bruler: the first character typed after Command-R stayed after Command-Z). Each variant once after
# a fresh boot: two lines, "Alpha bravo." and "Charlie delta.", then the steps, the Edit menu
# (US5-<v>-menu), Command-Z, the menu again (US5-<v>-after) and "#"; logged (docs/US5/<v>.log),
# photographed (US5-<v>) and saved (<v>.wn). Pictures US5-<v>-<step> in between where named.
#   key      Command-R, "x"            key2     Command-R, "xy"
#   keymid   a click in the second line first       keysel    "bravo" selected first
#   keyundo  Command-R alone            keyback  Command-R, Backspace      keyret   Command-R, Return
#   keyleft  Command-R, the left arrow, "x"         keyclick  Command-R, a click in the text, "x"
#   keybold  Command-R, Command-B, "x"  keytwice Command-R twice, "x"
#   click click2 clickmid clickback     the same with a click on the ruler instead of Command-R
#   tab      a click on the ruler, a tab stop set, "x"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/US5
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "US5-$name-$1" > /dev/null; }
ONLY=" $* "
mkdir -p "$OUT"
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  m type 'Alpha bravo.'; m key Return; m type 'Charlie delta.'; sleep 0.5
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.8; done
  step typed; m hold 91 9 "US5-$name-menu" > /dev/null; sleep 0.5
  m key alt+z; sleep 1
  step undone; m hold 91 9 "US5-$name-after" > /dev/null; sleep 0.5
  m type '#'; sleep 0.5
  unset M_LOG
  step end
  "$H/savedoc" "US5 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
R='m key alt+r; sleep 1; step ruler'
C='m click 300 30; sleep 1; step ruler'
variant key "$R" 'm type x'
variant key2 "$R" 'm type xy'
variant keymid 'm click 120 72' "$R" 'm type x'
variant keysel 'm dclick 120 72' "$R" 'm type x'
variant keyundo "$R"
variant keyback "$R" 'm key BackSpace'
variant keyret "$R" 'm key Return'
variant keyleft "$R" 'm key Left' 'm type x'
variant keyclick "$R" 'm click 120 200' 'm type x'
variant keybold "$R" 'm key alt+b' 'm type x'
variant keytwice "$R" "$R" 'm type x'
variant click "$C" 'm type x'
variant click2 "$C" 'm type xy'
variant clickmid 'm click 120 72' "$C" 'm type x'
variant clickback "$C" 'm key BackSpace'
variant tab "$C" 'm drag 227 53 260 36' 'm type x'
"$H/wn" stop > /dev/null
