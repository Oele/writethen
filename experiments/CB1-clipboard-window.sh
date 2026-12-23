#!/bin/bash
# CB1: Edit ▸ Show Clipboard. "Alpha bravo" is typed, "bravo" bold, Return, "Delta echo." Pictures
# CB1-<variant>-<step>. Each after a fresh boot.
#   empty     shown with nothing copied: the window, the Edit menu while it is there
#   text      everything copied, then shown; the Edit menu; a click in it and "x" typed; ⌘W
#   live      the document's window made less tall, the clipboard shown, the document clicked,
#             "bravo" copied, then "Delta" cut
#   long      twenty lines of three sizes copied, then shown
#   ruler     a centred paragraph copied, then shown
#   select    shown with text; a double click on "bravo" in it, ⌘A, and "z" typed
#   mark      the paragraph with its end copied
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "CB1-$name-$1" > /dev/null; }
show() { m menu 90 9 110 267; sleep 2; }
menu() { m hold 90 9 "CB1-$name-$1" > /dev/null; sleep 0.5; }
TEXT='m type "Alpha "; m key alt+b; m type bravo; m key alt+b; m key Return; m type "Delta echo."; sleep 0.5'
ALL='m key alt+a; sleep 0.3; m key alt+c; sleep 0.8'
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close; m new; sleep 0.5
  for c in "$@"; do eval "$c"; sleep 0.5; done
  echo "$name done"
}
variant empty show 'shot open' 'menu edit' 'm key alt+w; sleep 1; shot closed'
variant text "$TEXT" "$ALL" show 'shot open' 'menu edit' 'm hold 53 9 CB1-text-file > /dev/null' 'm click 150 480; sleep 0.5; m type x; sleep 0.5; shot typed' 'm key alt+w; sleep 1; shot closed'
variant live "$TEXT" 'm drag 621 589 621 480; sleep 1' show 'shot open' 'm click 300 200; sleep 0.8' 'm dclick 125 70; m key alt+c; sleep 1; shot copied' 'm dclick 90 88; m key alt+x; sleep 1; shot cut'
variant long 'for k in 1 2 3 4 5 6 7 8 9 10; do m type "Line number $k, and some more words to make it long enough to reach the right margin of it"; m key Return; done' "$ALL" show 'shot open' 'm hold 90 9 CB1-long-edit > /dev/null'
variant ruler "$TEXT" 'm click 118 30; sleep 0.8; m click 138 53; sleep 0.8; m click 300 300; sleep 0.5' "$ALL" show 'shot open'
variant select "$TEXT" "$ALL" show 'm dclick 88 541; sleep 0.8; shot word' 'm key alt+a; sleep 0.8; shot all' 'm type z; sleep 0.8; shot typed'
variant mark "$TEXT" 'm tclick 90 70; sleep 0.5; m key alt+c; sleep 0.8' show 'shot open'
"$H/wn" stop > /dev/null
