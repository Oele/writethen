#!/bin/bash
# LD1: tab leaders, which WriteNow's on-screen help describes: a character typed before the Tab key is
# let go fills the tab's room. "one" is typed at the 2" stop, so that the tab after it goes to 6"; then
# "m lead" holds Tab while it presses the keys given, and "two" follows. Each variant after a fresh boot,
# logged (docs/LD1/<v>.log), photographed (LD1-<v>) and saved (<v>.wn):
#   dot      a full stop
#   three    a full stop, a hyphen and a full stop during one Tab
#   word     "abc" during one Tab: what a fast typist does by accident
#   shifted  Shift and "b"
#   bullet   Option-8; apple: Shift-Option-K, a character that files escape
#   space    a space; return: Return; delete: the Delete key; left: the left arrow; bold: Command-B
#   hold     Tab held for 1.5 seconds before the full stop; holdafter: also after it
#   holdtab  Tab held for 1.5 seconds and nothing else; holdx: the letter x, does that repeat?
#   shift    Shift-Tab, then the full stop; option: Option-Tab
#   over     "bravo" chosen in "alpha bravo charlie", then Tab and the full stop
#   middle   between "one" and "two"
#   undo     Command-Z after "two", photographed (LD1-undo-1), and Command-Z again; undotab: Command-Z
#            right after the tab, photographed with the Edit menu
#   gone     Delete after the tab
#   later    a full stop typed after Tab was let go
#   copy     Select All, Copy, the right arrow and Paste
#   retype   the tab chosen with Shift-left and "-" typed over it
#   plain    Tab again over a chosen tab with a leader
#   case     a leader "a", then Select All and Change Case to capitals
#   count    Count… (LD1-count-count)
#   find     Find of a tab copied from the text (LD1-find-found)
#   cell     in a table's first cell; cellopt: with Option-Tab there; cellhold: Tab held 1.5 seconds;
#            cell2 and cell3: as cellopt in the second and the third cell, after an "x" in the first
#   center   in a centred paragraph; right: in a right-aligned one
#   header   in a new header
#   signs    leaders with Show Invisibles on
#   asText asBreaks asRtf as22   dot, saved as those types too (<v>.txt, .rtf, .22)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/LD1
m() { "$H/m" "$@"; }
look() { "${WRITETHEN_PYTHON:-python3}" "$H/look" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "LD1-$name$1" > /dev/null; }
menu() { m move 790 590; sleep 0.3; m hold 91 9 "LD1-$name-$1" > /dev/null; sleep 0.5; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  sleep 1; export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  unset M_LOG
  shot ''
  "$H/savedoc" "LD1 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  if [ -n "${also:-}" ]; then
    "$H/savedoc" "LD1 $name b" "$OUT/$name.$also" "$also" > /dev/null || echo "$name: not saved as $also"
    also=
  fi
  echo "$name done"
}
mkdir -p "$OUT"
ONE='m key Tab Tab; m type one'
DOT="$ONE; m lead period; m type two"
CELLS='m key alt+shift+t; sleep 1; m key Return; sleep 1.5'
variant dot "$DOT"
variant three "$ONE" 'm lead period minus period' 'm type two'
variant word "$ONE" 'm lead a b c' 'm type two'
variant shifted "$ONE" 'm lead shift+b' 'm type two'
variant bullet "$ONE" 'm lead super+8' 'm type two'
variant apple "$ONE" 'm lead shift+super+k' 'm type two'
variant space "$ONE" 'm lead space' 'm type two'
variant return "$ONE" 'm lead Return' 'm type two'
variant delete "$ONE" 'm lead BackSpace' 'm type two'
variant left "$ONE" 'm lead Left' 'm type two'
variant bold "$ONE" 'm lead alt+b' 'm type two'
variant hold "$ONE" 'm lead wait period' 'm type two'
variant holdafter "$ONE" 'm lead period wait' 'm type two'
variant holdtab "$ONE" 'm lead wait' 'm type two'
variant holdx "$ONE" 'DISPLAY=$WRITETHEN_DISPLAY xdotool keydown x; sleep 1.5; DISPLAY=$WRITETHEN_DISPLAY xdotool keyup x' 'm type two'
variant shift "$ONE" 'm lead shift+Tab period' 'm type two'
variant option "$ONE" 'm lead super+Tab period' 'm type two'
variant over 'm type "alpha bravo charlie"' 'm key super+Left super+Left' 'm key super+shift+Right' 'shot -chosen' 'm lead period' 'm type two'
variant middle 'm key Tab Tab; m type onetwo' 'm key Left Left Left' 'm lead period'
variant undo "$DOT" 'menu 0' 'm key alt+z' 'menu 1' 'm key alt+z'
variant undotab "$ONE" 'm lead period' 'menu 0' 'm key alt+z' 'menu 1'
variant gone "$ONE" 'm lead period' 'm key BackSpace' 'm type two'
variant later "$ONE" 'm lead' 'm type .two'
variant copy "$DOT" 'm key alt+a' 'm key alt+c' 'm key Right' 'm key alt+v'
variant retype "$ONE" 'm lead period' 'm key shift+Left' 'm type -'
variant plain "$ONE" 'm lead period' 'm key shift+Left' 'm lead'
variant case "$ONE" 'm lead a' 'm type two' 'm key alt+a' \
  'm key shift+alt+w; look wait-dark 275 170 276 300 120 10; sleep 0.5; shot -dialog; m key Return; sleep 1'
variant count "$DOT" 'm menu 90 9 110 219; sleep 1.2; shot -count; m key Return; sleep 1'
variant find "$DOT" 'm key shift+Left shift+Left shift+Left; m key Left; m key shift+Left; m key alt+c' 'm key alt+Up' \
  'm key alt+f; sleep 1.5' 'm key alt+v; sleep 0.5; m key Return; sleep 1.5' 'shot -found' 'm key Return; m click 560 50; sleep 1'
variant cell "$CELLS" 'm type a' 'm lead period' 'm type two'
variant cellopt "$CELLS" 'm type a' 'm lead super+Tab period' 'm type two'
variant cellhold "$CELLS" 'm type a' 'm lead wait period' 'm type two'
variant cell2 "$CELLS" 'm type x; m key Tab; m type a' 'm lead super+Tab period' 'm type two'
variant cell3 "$CELLS" 'm type x; m key Tab Tab; m type a' 'm lead super+Tab period' 'm type two'
variant center 'm click 73 36; sleep 0.8; m click 139 53; sleep 0.5; m click 200 200; sleep 0.6' 'm type one' 'm lead period minus' 'm type two'
variant right 'm click 73 36; sleep 0.8; m click 168 53; sleep 0.5; m click 200 200; sleep 0.6' 'm type one' 'm lead period minus' 'm type two'
variant header 'm key shift+alt+h; sleep 2' 'm type one' 'm lead period' 'm type two'
variant signs "$DOT" 'm key alt+semicolon'
also=text; variant asText "$DOT"
also=textlb; variant asBreaks "$DOT"
also=rtf; variant asRtf "$DOT"
also=wn22; variant as22 "$DOT"
"$H/wn" stop > /dev/null
