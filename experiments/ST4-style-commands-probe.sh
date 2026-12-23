#!/bin/bash
# ST4a: where the remaining style commands' controls are, in pictures only (once, nothing
# saved): in a new document with "Alpha" typed,
#   ST4a-custom      the Custom menu held open with the insertion point in plain text
#   ST4a-pdialog     Paragraph Styles ▸ New…, its pop-ups held open in turn: ST4a-pkey (⌘ Key),
#                    ST4a-pnext (Next paragraph use), ST4a-pbase (Base this style on); Cancel
#   ST4a-cdialog     Character Styles ▸ New…, photographed (its ⌘ Key pop-up's place); Cancel
#   ST4a-import      Custom ▸ Import Styles…, photographed; Cancel (⌘.)
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
m() { "$H/m" "$@"; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1.5; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1.5; }
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
m new
m type Alpha; sleep 0.5
m hold 200 9 ST4a-custom > /dev/null; sleep 0.5
pstyle 123
m shot ST4a-pdialog > /dev/null
m popup 265 229 ST4a-pkey > /dev/null; sleep 0.5
m popup 383 251 ST4a-pnext > /dev/null; sleep 0.5
m popup 383 272 ST4a-pbase > /dev/null; sleep 0.5
m shot ST4a-pafter > /dev/null
m click 520 374; sleep 1
cstyle 139
m shot ST4a-cdialog > /dev/null
m key alt+period; sleep 1
m shot ST4a-cafter > /dev/null
m menu 200 9 240 203; sleep 2
m shot ST4a-import > /dev/null
m key alt+period; sleep 1
m shot ST4a-end > /dev/null
"$H/wn" stop > /dev/null
echo done
