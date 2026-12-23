#!/bin/bash
# T17: does the Typing step outlive a move to another table cell? E2 found that moving the
# insertion point keeps it: Command-Z after a click still undoes the typing before it. In T11's
# document (a table of A1 to C3 between "above" and "below"), each variant after a fresh boot,
# logged (docs/T17/<v>.log), the Edit menu photographed before and after Command-Z
# (T17-<v>-menu, T17-<v>-after), the window after it (T17-<v>), and saved (<v>.wn):
#   tab        "z" typed after "A1", Tab (B1's text selected)
#   shifttab   "z" typed after "C3", Shift-Tab
#   click      "z" typed after "A1", a click after "C3"
#   down       "z" typed after "A1", the Down key
#   tabtype    "z" typed after "A1", Tab, "y" typed over B1
#   cellmain   "z" typed after "A1", a click after "below" in the main text
#   maincell   "z" typed after "below", a click after "A1"
#   tabtwice   as tab, with Command-Z once more
#   tabend     Tab after "C3", which adds a row
#   typeend    "z" typed after "C3", then Tab
#   endtwice   as tabend, with Command-Z once more
#   type       "z" typed after "A1" and nothing else, for comparison
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/T17
SHARED=$LAB/shared/T17
m() { "$H/m" "$@"; }
undo() { # Command-Z with the Edit menu photographed before and after
  m move 790 590; sleep 0.3; m hold 91 9 "T17-$name-menu" > /dev/null; sleep 0.5
  m key alt+z; sleep 0.8
  m move 790 590; sleep 0.3; m hold 91 9 "T17-$name-after" > /dev/null; sleep 0.5
}
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  m close
  cp "$LAB/sources/T11/table3" "$SHARED/table3"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/table3"; head -c 22 /dev/zero >> "$SHARED/.finf/table3"
  "$H/opendoc" "Unix:T17:table3" > /dev/null; sleep 2
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "T17-$name" > /dev/null
  "$H/savedoc" "T17 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT" "$SHARED/.finf"
A1='m click 97 91; m type z' C3='m click 440 133; m type z'
variant tab "$A1" 'm key Tab' undo
variant shifttab "$C3" 'm key shift+Tab' undo
variant click "$A1" 'm click 440 133' undo
variant down "$A1" 'm key Down' undo
variant tabtype "$A1" 'm key Tab' 'm type y' undo
variant cellmain "$A1" 'm click 300 152' undo
variant maincell 'm click 300 152; m type z' 'm click 97 91' undo
variant tabtwice "$A1" 'm key Tab' undo 'm key alt+z'
variant tabend 'm click 440 133' 'm key Tab' undo
variant typeend "$C3" 'm key Tab' undo
variant endtwice 'm click 440 133' 'm key Tab' undo 'm key alt+z'
variant type "$A1" undo
