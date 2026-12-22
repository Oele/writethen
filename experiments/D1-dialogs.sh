#!/bin/bash
# D1: every dialog and helper window reachable from the menus, with a one-line document.
#
# Opens each one, takes screenshot D1-<name>.png in the lab's shots folder and closes it again
# without changing anything: Command-period cancels the dialogs, Command-W closes the windows,
# Return dismisses the word count. "About WriteNow…" is left out: in the lab it quits WriteNow
# with error type 4.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
m() { "$H/m" "$@"; }
shot() { sleep 2; m move 790 590; sleep 0.3; m shot "D1-$1" > /dev/null; }
dlg() { m menu "$2" 9 "$3" "$4"; shot "$1"; m key alt+period; sleep 1.2; }   # name, menu x, item x, item y
win() { m menu "$2" 9 "$3" "$4"; shot "$1"; m key alt+w; sleep 1.2; }

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m type 'The quick brown fox jumps.'; sleep 0.3

# File
dlg open 53 80 43
dlg insertdoc 53 80 59
dlg saveas 53 80 123
dlg pagesetup 53 80 171
dlg preview 53 80 187
dlg print 53 80 203
dlg merge 53 80 219
m menu 53 9 80 235; shot mergehelper-data; m key alt+period; shot mergehelper; m key alt+w; sleep 1.2
dlg prefs 53 80 283
# Edit
win find 90 110 155
win spell 90 110 203
m menu 90 9 110 219; shot count; m key Return; sleep 1.2
m key alt+a; sleep 0.3; dlg changecase 90 110 235; m click 300 70; sleep 0.3
win clipboard 90 110 267
# Format
dlg table 139 170 91
dlg datetime 139 170 155
dlg hline 139 170 203
# Custom
m submenu 200 9 240 123 400 123; shot newparastyle; m key alt+period; sleep 1.2
m submenu 200 9 240 139 400 139; shot newcharstyle; m key alt+period; sleep 1.2
m menu 200 9 230 171; shot editstyle; m key Return; shot editstyle-edit; m key alt+period; sleep 1.2; m key alt+period; sleep 1.2
dlg importstyles 200 230 203
# Size, View
dlg sizeother 293 310 203
dlg gotopage 381 400 203
dlg cleanup 381 400 235
# Closing a changed document
m key alt+w; shot savechanges; m key alt+period; sleep 1
shot end
"$H/wn" stop
