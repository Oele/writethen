#!/bin/bash
# US3: what editing.md still asked of styles. Each variant after a fresh boot, photographed (US3-<v>),
# logged (docs/US3/<v>.log; a source document's steps not) and saved (<v>.wn). The sources are made and
# saved on Macintosh HD first (docs/US3/<v>-source.wn).
#   import      a source with the 18-point paragraph style "Imported", brought into "Alpha" with
#               Import Styles…; the Edit menu (US3-import-menu), Command-Z, the menu (-after)
#   redo        the same, and Command-Z again
#   order       a source with the paragraph styles "Zulu", "Alfa" and "Mike", made in that order
#   kindpara    the source's "Imported" is a character style, the document's a paragraph style of 14
#               points, given to "Alpha"
#   kindchar    the other way round, the document's bold
#   taken       New… and OK twice for paragraph styles, in "Alpha" and "Bravo": the name the third New…
#               proposes (US3-taken-name); takengap: after Paragraph Style-1 was deleted
#   takenchar   the same as taken with character styles
#   plain       "bravo" in a bold 18-point character style, chosen, Command-T; plainlocal: and made italic
#               by hand before; plaintyped: Command-T with the insertion point after "bravo", "x" typed
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/US3
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.3; done; }
shot() { local log=${M_LOG:-}; m move 790 590; sleep 0.5; m shot "US3-$name$1" > /dev/null; }
pstyle() { m submenu 200 9 240 123 410 "$1"; sleep 1.2; }
cstyle() { m submenu 200 9 240 139 410 "$1"; sleep 1.2; }
size() { m menu 293 9 320 "$1"; sleep 0.8; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; sleep 1
  unset M_LOG
  for c in "$@"; do
    if [ "$c" = log ]; then export M_LOG=$OUT/$name.log; : > "$M_LOG"; continue; fi
    eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.5
  done
  unset M_LOG
  shot ''
  "$H/savedoc" "US3 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
PNAMED() { pstyle 123; size "$2"; m type "$1"; sleep 0.3; k Return; sleep 1.2; }
CNAMED() { cstyle 139; k alt+b; m type "$1"; sleep 0.3; k Return; sleep 1.2; }
SOURCE='"$H/savedoc" "US3 source" "$OUT/$name-source.wn" > /dev/null; m close; sleep 1; m new; sleep 1.5'
IMPORT='OPENDOC_MENU="200 9 240 203" "$H/opendoc" "Macintosh HD:US3 source"; sleep 2'
UNDO='m move 790 590; m hold 91 9 "US3-$name-menu" > /dev/null; sleep 0.5; k alt+z; sleep 1; m hold 91 9 "US3-$name-after" > /dev/null; sleep 0.5'
mkdir -p "$OUT"
variant import 'm type Source' 'PNAMED Imported 91' "$SOURCE" log 'm type Alpha' "$IMPORT" "$UNDO"
variant redo 'm type Source' 'PNAMED Imported 91' "$SOURCE" log 'm type Alpha' "$IMPORT" "$UNDO" 'k alt+z'
variant order 'm type Source' 'PNAMED Zulu 91' 'PNAMED Alfa 75' 'PNAMED Mike 43' "$SOURCE" log 'm type Alpha' "$IMPORT"
variant kindpara 'm type Source' 'CNAMED Imported' "$SOURCE" log 'm type Alpha' 'PNAMED Imported 75' "$IMPORT"
variant kindchar 'm type Source' 'PNAMED Imported 91' "$SOURCE" log 'm type Alpha' 'm dclick 90 72' 'CNAMED Imported' "$IMPORT"
variant taken log 'm type Alpha; k Return; m type Bravo' 'pstyle 123; k Return; sleep 1.2' 'm click 80 72' 'pstyle 123; shot -second; k Return; sleep 1.2' \
  'pstyle 123; shot -name; k alt+period; sleep 0.8'
variant takengap log 'm type Alpha; k Return; m type Bravo' 'pstyle 123; k Return; sleep 1.2' 'm click 80 72' 'pstyle 123; k Return; sleep 1.2' \
  'k alt+shift+e; sleep 1.5; m click 260 253; sleep 0.5; shot -list; m click 324 352; sleep 1.5' 'pstyle 123; shot -name; k alt+period; sleep 0.8'
variant takenchar log "m type 'Alpha bravo'" 'm dclick 90 72' 'cstyle 139; k Return; sleep 1.2' 'm dclick 129 72' 'cstyle 139; k Return; sleep 1.2' \
  'cstyle 139; shot -name; k alt+period; sleep 0.8'
STYLED="m type 'Alpha bravo charlie.'; m dclick 129 72; k alt+b; size 91; cstyle 139; k Return; sleep 1.2"
variant plain log "$STYLED" 'k alt+t'
variant plainlocal log "$STYLED" 'k alt+i alt+t'
variant plaintyped log "$STYLED" 'k Right alt+t; m type x'
"$H/wn" stop > /dev/null
