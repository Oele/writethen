#!/bin/bash
# MG4: File ▸ Merge Helper and its two pop-up menus, and merging to the printer. Set up as MG1; kept
# in docs/MG4; `shot` photographs steps (MG4-<v>-<step>).
#   fields      the helper opened with a data document; the field names; two of them put in
#   names       the same with names that are quoted, doubled, empty and long
#   selected    a field put in with "friend" selected; then a command
#   within      a field put in between two letters
#   format      a field put in after bold text
#   dataagain   DATA… in a letter that names a data document already
#   named       the helper in such a letter
#   cancel      the data dialog cancelled, then the field names and « put in
#   menu        the File menu while the helper is there; ⌘M again; closed with its box, and opened again
#   text        a text file as the data document
#   onlynames   a data document with names alone; nodata an empty one
#   undo        Undo after putting in a field
#   printer     Merge… ▸ Printer to a file, and what is there after it
#   printcancel Printer, and Cancel in the Print dialog
#   cancelled   Cancel in the Merge dialog
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG4
. "$HERE/experiments/MG-common"
CITIES='Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\nCarla\tOslo\t52'
shot() { m move 790 590; sleep 0.3; m shot "MG4-$name-$1" > /dev/null; }
helper() { m key alt+m; look wait-dark 236 170 237 300 100 15; sleep 1; }
choose() { m type data; sleep 0.8; m key Return; look wait-light 236 170 237 300 90 20; sleep 2; }
names() { m popup 478 581 "MG4-$name-$1" > /dev/null; sleep 1; } # it leaves the title chosen
fieldname() { m pick 478 581 445 "$1"; sleep 1; } # three names: 555, 571, 587
shut() { m key alt+w; sleep 1; } # else Save As… is dimmed
command() { m pick 320 581 320 "$1"; sleep 1; }

variant fields 'Dear , bye' "$CITIES" 'm click 102 82; sleep 0.8' helper 'shot dialog' choose 'shot open' 'names names' 'shot after'
variant names 'Dear ' '"First, second"\tName\tName\t\tA very long field name that goes on and on\tx\nAnn\tB\tC\tD\tE\tF' \
  'm click 300 82; sleep 0.8' helper choose 'names names' 'shot after'
# Opening the helper puts «DATA data» before the text: places in "friend" are those after that.
# The document's window covers the helper once it is clicked: ⌘M brings that back.
variant selected 'Dear friend, bye' "$CITIES" helper choose 'm click 300 82; sleep 0.5; m dclick 199 82; sleep 0.8; m key alt+m; sleep 2; shot open' \
  'fieldname 571; shot one' 'command 437; shot two' shut
variant within 'Dear friend, bye' "$CITIES" helper choose 'm click 300 82; sleep 0.5; m click 199 82; sleep 0.8; m key alt+m; sleep 2' \
  'fieldname 571; shot one' 'm type x' 'command 533; m type y' shut
LETTER_OPTIONS=--marks variant format '<bold|Dear friend>, bye' "$CITIES" helper choose 'm click 300 82; sleep 0.5; m click 199 82; sleep 0.8; m key alt+m; sleep 2' \
  'fieldname 571' 'command 437' shut
variant dataagain '«DATA old»Dear friend' "$CITIES" 'm click 300 82; sleep 0.8' helper choose 'command 549; shot dialog; choose; shot after' 'm type x' shut
variant datalater 'Dear «DATA old» friend «DATA older»' "$CITIES" 'm click 300 82; sleep 0.8' helper choose 'shot open' 'm type x' \
  'm hold 90 9 MG4-datalater-edit > /dev/null'
variant named '«DATA data»Dear friend' "$CITIES" 'm click 300 82; sleep 0.8' 'm key alt+m; sleep 3; shot open' 'names names' shut
variant cancel 'Dear ' "$CITIES" 'm click 300 82; sleep 0.8' helper 'm click 514 272; sleep 1.5; shot open' 'names names' 'command 565; command 581' 'm type z' shut
variant menu 'Dear ' "$CITIES" 'm click 300 82; sleep 0.8' helper choose 'm hold 53 9 MG4-menu-file > /dev/null' 'm key alt+m; sleep 2; shot again' \
  'm click 255 554; sleep 1; shot closed' 'm key alt+m; sleep 2; shot reopened' 'names names'
variant text 'Dear ' 'txt:Name\tCity\nAnn\tParis\n' 'm click 300 82; sleep 0.8' helper choose 'shot question; m key Return; sleep 2' 'names names'
variant onlynames 'Dear ' 'Name\tCity' 'm click 300 82; sleep 0.8' helper choose 'shot open; names names'
variant nodata 'Dear ' ' ' 'm click 300 82; sleep 0.8' helper choose 'shot open' 'if dialog_up; then m key Return; sleep 1; fi; names names'
variant undo 'Dear friend' "$CITIES" 'm click 300 82; sleep 0.8' helper choose 'fieldname 571' 'm hold 90 9 MG4-undo-edit > /dev/null' 'm key alt+z; sleep 1' shut

printer() { m menu 53 9 80 219; sleep 1.5; m key Return; sleep 4; }
variant cancelled '«DATA data»Dear «Name»' "$CITIES" 'm menu 53 9 80 219; sleep 1.5; m click 377 295; sleep 2'
variant printcancel '«DATA data»Dear «Name»' "$CITIES" printer 'shot dialog; m click 598 73; sleep 3'
variant printer '«DATA data»Dear «Name»' "$CITIES" printer 'm click 448 139; sleep 1; shot file; m key Return; sleep 4; shot saving' \
  'm key Return; sleep 8; shot printed' 'm key Return; sleep 6; shot later'
"$H/wn" stop > /dev/null
