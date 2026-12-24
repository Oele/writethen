#!/bin/bash
# RT3: how WriteNow recognises an RTF file, what it calls the document, and what Save, Close,
# Insert Document/Graphic… and Import Styles… do with it. The files are RT2's (run that first: it
# leaves them in $WRITETHEN_LAB/sources/RT2), on a second disk (harness/mkdisk).
#   textedit    align, of type TEXT and creator ttxt, as another program leaves it, All Types
#   rtftype     align, of type "RTF "
#   chosen      the first file, with RTF chosen in the list of types
#   nortf       a plain text, with RTF chosen
#   cut         word, cut off in the middle; garbage   an RTF header with nonsense after it
#   name        align, called "letter.rtf"
#   save        the name again; the File menu held open (RT3-save-menu), then ⌘S (RT3-save-dialog)
#   close       ⌘W at once (RT3-close-asked)
#   insert      "Alpha bravo", align put in before "bravo", "#" typed
#   insertstyles insertnotes insertbands inserttable insertmargins   the same with those files
#   import      Import Styles… with styles in a document "Alpha"; importbare with bare
# docs/RT3/<v>.wn is the document afterwards, <v>.files what is on the second disk then.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/RT3
SOURCES=$LAB/sources/RT2
m() { "$H/m" "$@"; }
shot() { m move 790 590; sleep 0.5; m shot "RT3-$1" > /dev/null; }
mkdir -p "$OUT"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
ONLY=" $* "
variant() { # variant NAME FILE MACNAME:TYPE:CREATOR COMMANDS...
  local c name=$1 file=$2 as=$3; shift 3
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file=$as"
  "$H/wn" start > /dev/null; m close
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5; done
  shot "$name"
  "$PY" - "$WRITETHEN_SECOND_DISK" > "$OUT/$name.files" <<'PYEOF'
import sys, machfs
v = machfs.Volume(); v.read(open(sys.argv[1], 'rb').read())
for name, f in v.items():
    if isinstance(f, machfs.File): print(name, f.type.decode('mac_roman'), f.creator.decode('mac_roman'), len(f.data), len(f.rsrc), sep='\t')
PYEOF
  "$H/savedoc" "RT3 $name" "$OUT/$name.wn" > /dev/null 2>&1 || { shot "$name-unsaved"; echo "$name: not saved"; }
  echo "$name done"
}
opened() { "$H/opendoc" "Work:$1"; sleep 4; }
insert() { OPENDOC_MENU="53 9 80 59" "$H/opendoc" "Work:$1"; sleep 4; m type '#'; }
main='m new; m type "Alpha bravo"; m click 107 72; sleep 0.8'
work=$LAB/run/rt3; mkdir -p "$work"
printf 'Just words\rand more' > "$work/words"
head -c 3000 "$SOURCES/word" > "$work/cut"
{ printf '{\\rtf1\\ansi '; head -c 300 /dev/zero | tr '\0' '}'; printf 'after{{{{ \\u \\zz-99999999999 \\par end'; } > "$work/garbage"
variant textedit "$SOURCES/align" source:TEXT:ttxt 'opened source'
variant rtftype "$SOURCES/align" 'source:RTF :MSWD' 'opened source'
variant chosen "$SOURCES/align" source:TEXT:ttxt 'OPENDOC_TYPE=rtf opened source'
variant nortf "$work/words" source:TEXT:ttxt 'OPENDOC_TYPE=rtf opened source'
variant cut "$work/cut" source:TEXT:MSWD 'opened source'
variant garbage "$work/garbage" source:TEXT:MSWD 'opened source'
variant name "$SOURCES/align" letter.rtf:TEXT:MSWD 'opened letter'
variant save "$SOURCES/align" letter.rtf:TEXT:MSWD 'opened letter' 'm hold 53 9 RT3-save-menu > /dev/null' \
  'm key alt+s; sleep 3; shot save-dialog; m key alt+period; sleep 1.5'
variant close "$SOURCES/align" source:TEXT:MSWD 'opened source' 'm key alt+w; sleep 3; shot close-asked; m key alt+period; sleep 1.5'
variant insert "$SOURCES/align" source:TEXT:MSWD "$main" 'insert source'
variant insertstyles "$SOURCES/styles" source:TEXT:MSWD "$main" 'insert source'
variant insertnotes "$SOURCES/notes" source:TEXT:MSWD "$main" 'insert source'
variant insertbands "$SOURCES/bands" source:TEXT:MSWD "$main" 'insert source'
variant inserttable "$SOURCES/table" source:TEXT:MSWD "$main" 'insert source'
variant insertmargins "$SOURCES/margins" source:TEXT:MSWD "$main" 'insert source'
variant import "$SOURCES/styles" source:TEXT:MSWD 'm new; m type Alpha' \
  'OPENDOC_MENU="200 9 240 203" "$H/opendoc" Work:source; sleep 4'
variant importbare "$SOURCES/bare" source:TEXT:MSWD 'm new; m type Alpha' \
  'OPENDOC_MENU="200 9 240 203" "$H/opendoc" Work:source; sleep 4'
"$H/wn" stop > /dev/null
