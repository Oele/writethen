#!/bin/bash
# H1: Format ▸ Insert Horizontal Line… First its two pop-up menus, photographed held open
# (H1-popline, H1-popfill). Then, each in a new document of the same boot, logged
# (docs/H1/<v>.log), photographed (H1-<v>), saved (<v>.wn) and exported as Text (<v>.txt):
#   plain      "above", Return, the line as the dialog opens, Return, "below"; also printed
#   inline     "Alpha", the line, "bravo": does it take a line of its own?
#   first      the line in an empty document, "x" typed
#   back       "Alpha", the line, Backspace
#   arrows     "ab", the line, "cd", Left three times, "#"
#   click      "above", Return, the line, a click on it, photographed (H1-click-chosen), "x"
# (The other choices of Line and Fill wait for what the pop-ups show.)
#   undo       "Alpha", the line, the Edit menu (H1-undo-menu), Undo
#   indent     "Alpha", the ruler's left margin to 2", the line: how wide is it?
#   center     the same with centred text
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/H1
m() { "$H/m" "$@"; }
step() { m move 790 590; sleep 0.5; m shot "H1-$name-$1" > /dev/null; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  m new
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  m move 790 590; sleep 0.5; m shot "H1-$name" > /dev/null
  "$H/savedoc" "H1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  "$H/savedoc" "H1 $name t" "$OUT/$name.txt" text > /dev/null || echo "$name: no text"
  if [ "$name" = plain ]; then "$H/printps" "H1 $name.ps" "$OUT/$name.ps" > /dev/null || echo "$name: not printed"; fi
  m closeany
  echo "$name done"
}
mkdir -p "$OUT"
OPEN='m menu 139 9 170 203; sleep 1.2'
OK='m click 481 294; sleep 1'
LINE="$OPEN; $OK"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
if [ "$ONLY" = "  " ]; then
  eval "$OPEN"
  m popup 393 207 H1-popline > /dev/null; sleep 0.5
  m popup 393 234 H1-popfill > /dev/null; sleep 0.5
  m key alt+period; sleep 1
fi
m close
variant plain 'm type above' 'm key Return' "$LINE" 'm key Return' 'm type below'
variant inline 'm type Alpha' "$LINE" 'm type bravo'
variant first "$LINE" 'm type x'
variant back 'm type Alpha' "$LINE" 'm key BackSpace'
variant arrows 'm type ab' "$LINE" 'm type cd' 'm key Left' 'm key Left' 'm key Left' 'm type "#"'
variant click 'm type above' 'm key Return' "$LINE" 'm click 300 90' 'step chosen' 'm type x'
variant undo 'm type Alpha' "$LINE" 'm hold 90 9 H1-undo-menu > /dev/null' 'm key alt+z'
variant indent 'm type Alpha' 'm click 73 36; sleep 0.8' 'm drag 73 36 145 36; sleep 0.8' 'm click 300 300' 'm key alt+Down' "$LINE"
variant center 'm type Alpha' 'm click 73 36; sleep 0.8' 'm click 139 53; sleep 0.8' 'm click 300 300' 'm key alt+Down' "$LINE"
"$H/wn" stop > /dev/null
