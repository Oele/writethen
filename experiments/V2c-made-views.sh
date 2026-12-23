#!/bin/bash
# V2c: the View menu and the screen while a header, a footer and a footnote are made in
# WriteNow itself. V2 found Header/Footer View disabled in a document whose header and footer
# WriteThen's writer had made. In a new document: "Line one", Return, "Line two"; then
#   Insert New Header (⇧⌘H), "Head", Document View (⌘D);
#   Insert New Footer (⇧⌘F), "Foot", Document View;
#   Insert New Footnote (⇧⌘N), "Note", Document View;
#   Show Markers (⌘Y).
# The window is photographed after each step (V2c-<step>) and the View menu held open after
# each (V2c-<step>-menu). The document is then discarded (V2d saves such documents: the Save
# dialog did not come up here after Show Markers, once).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
: "${WRITETHEN_LAB:?}"
m() { "$H/m" "$@"; }
VIEW="382 9"
look() { # look STEP: the window, then the View menu held open
  m move 790 590; sleep 0.5; m shot "V2c-$1" > /dev/null
  m hold $VIEW "V2c-$1-menu" > /dev/null; sleep 0.5
}

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
m new
m type 'Line one'; m key Return; m type 'Line two'; sleep 0.5
look typed
m key shift+alt+h; sleep 2; look header
m type Head; sleep 0.5; look headtyped
m key alt+d; sleep 2; look headdone
m key shift+alt+f; sleep 2; look footer
m type Foot; sleep 0.5
m key alt+d; sleep 2; look footdone
m key shift+alt+n; sleep 2; look note
m type Note; sleep 0.5
m key alt+d; sleep 2; look notedone
m key alt+y; sleep 2; look markers
m discard
"$H/wn" stop > /dev/null
echo done
