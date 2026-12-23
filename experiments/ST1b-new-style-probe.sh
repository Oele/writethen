#!/bin/bash
# ST1b: what Paragraph Styles ▸ New… (⇧⌘Y) does to the selection and the Paragraph Styles
# submenu, photographed step by step (once): a new document, Size ▸ 14, "Alpha", ⇧⌘Y (shot
# ST1b-dialog), Return (ST1b-after), the Paragraph Styles submenu held open (ST1b-psub),
# Edit/Delete Style… (ST1b-edit, then Cancel).
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
: "${WRITETHEN_LAB:?}"
m() { "$H/m" "$@"; }
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
m new
m menu 293 9 320 75; sleep 0.5
m type Alpha; sleep 0.5
m key shift+alt+y; sleep 2; m shot ST1b-dialog > /dev/null
m key Return; sleep 1.5; m shot ST1b-after > /dev/null
m hold 200 9 ST1b-psub 240 123 > /dev/null; sleep 0.5
m menu 200 9 230 171; sleep 1.5; m shot ST1b-edit > /dev/null
m key alt+period; sleep 1
# The document is left unsaved; stopping the emulator ends the run.
"$H/wn" stop > /dev/null
echo done
