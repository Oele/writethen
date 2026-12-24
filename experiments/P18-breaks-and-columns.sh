#!/bin/bash
# P18: breaks, notes, headers and kept text with columns, and what is longer than a page. Each
# variant is a document of one-line paragraphs "Line 001" … in Geneva 12 (39 fill a page's or a
# column's window, P5 and P12), written by WriteThen's writer onto the shared volume, opened in a
# fresh WriteNow, photographed (with a note the first page's end too, P18-<v>-end, and notethree in Footnote
# View, P18-<v>-view) and printed to PostScript
# ($WRITETHEN_LAB/docs/P18/<v>.ps):
#   colone     40 lines in one column, a column break before line 011
#   coltwo     100 lines in two columns, a column break before line 011
#   colthree   100 lines in two columns, column breaks before lines 011, 021 and 031
#   collast    60 lines in two columns, a column break before line 050, in the second one
#   pagetwo    100 lines in two columns, a page break before line 011
#   pagelast   100 lines in two columns, a page break before line 050
#   colpage    100 lines in three columns, a column break before line 011, a page break before 021
#   note       100 lines in two columns, a note on lines 010 and 050
#   notethree  100 lines in three columns, a note on line 010
#   noteruled  40 lines in one column, a note on line 010 whose ruler goes from 2 to 5 inches
#   notefirst  the same, its first lines from 1.5 inches, and an ordinary note on line 011
#   notewidths, notenarrow   24 lines, each with a note of two equal paragraphs, the rulers' right ends from 50
#              to 73 points right of the left one, or from 73 to 50: where the first line of each breaks
#   notelast   100 lines in two columns, a note of five paragraphs on line 045
#   notelong   100 lines in two columns, a note of 30 paragraphs on line 010
#   notes      100 lines in two columns, a note on line 010 and one of 20 paragraphs on line 050
#   bands      100 lines in two columns with a header and a footer
#   keep       100 lines in two columns, lines 037 to 042 kept
#   huge       100 lines in one column, a note of 120 paragraphs on line 010
#   hugelast   10 lines, a note of 80 paragraphs on the last
#   hugebreak  20 lines, the same on line 010 and a page break before line 011
#   tall       100 lines, line 010 of 700 points, more than a page's window
#   taller     the same with 900 points, more than the paper
#   mid, midlow   line 025 of 300 points, line 035 of 200: less than a page, more than is left of it
#   keepafter  200 lines, lines 020 to 070 kept, a run longer than a page (P15 keeplong had 100)
#   keepfirst  200 lines, lines 001 to 050 kept
#   keepexact  200 lines, lines 020 to 058 kept, 39 lines
#   keepforty  200 lines, lines 020 to 059 kept
# The document is not saved. Give variant names to run only those. P18_FILES=1 only writes the documents,
# into $WRITETHEN_LAB/sources/P18; one that is there already is taken as it is.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P18
SHARED=$LAB/shared/P18
SOURCES=$LAB/sources/P18
m() { "$H/m" "$@"; }

VARIANTS=${*:-colone coltwo colthree collast pagetwo pagelast colpage note notethree noteruled notefirst notewidths notenarrow notelast notelong notes bands keep huge hugelast hugebreak tall taller mid midlow keepafter keepfirst keepexact keepforty}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
for v in $VARIANTS; do
  [ -n "${P18_FILES:-}" ] || [ ! -s "$SOURCES/$v" ] || continue
  (cd "$HERE/core" && cargo build -q --release --example wnrewrite)
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, sys
out, v = sys.argv[1], sys.argv[2]
count = {'colone': 40, 'noteruled': 40, 'notefirst': 40, 'notewidths': 24, 'notenarrow': 24, 'hugelast': 10, 'hugebreak': 20, 'collast': 60}.get(v, 200 if v in ('keepafter', 'keepfirst', 'keepexact', 'keepforty') else 100)
column = {'colone': [11], 'coltwo': [11], 'colthree': [11, 21, 31], 'collast': [50], 'colpage': [11]}.get(v, [])
page = {'pagetwo': [11], 'hugebreak': [11], 'pagelast': [50], 'colpage': [21]}.get(v, [])
kept = {'keep': range(37, 43), 'keepafter': range(20, 71), 'keepfirst': range(1, 51),
        'keepexact': range(20, 59), 'keepforty': range(20, 60)}.get(v, ())
notes = {'note': {10: 1, 50: 1}, 'notethree': {10: 1}, 'noteruled': {10: 1}, 'notefirst': {10: 1, 11: 1}, 'notewidths': dict.fromkeys(range(1, 25), 2),
         'notenarrow': dict.fromkeys(range(1, 25), 2), 'notelast': {45: 5}, 'notelong': {10: 30}, 'notes': {10: 1, 50: 20},
         'huge': {10: 120}, 'hugelast': {10: 80}, 'hugebreak': {10: 80}}.get(v, {})
high = {'tall': (10, 700), 'taller': (10, 900), 'mid': (25, 300), 'midlow': (35, 200)}.get(v)
lines = []
for i in range(1, count + 1):
    line = 'Line %03d' % i
    if i in notes:
        line += '^' + {('noteruled', 10): '{left=2 first=2 end=5}', ('notefirst', 10): '{left=2 first=1.5 end=5}',
                       ('notewidths', i): '{end=%.5f}' % (1 + (49 + i) / 72),
                       ('notenarrow', i): '{end=%.5f}' % (1 + (74 - i) / 72)}.get((v, i), '') + '|'.join('Note 010 part 001' if v in ('notewidths', 'notenarrow') else 'Note %03d part %03d' % (i, k) for k in range(1, notes[i] + 1))
    if i in kept:
        line = '~' + line
    if high and i == high[0]:
        line = 'flexible=%d|%s' % (high[1], line)
    if i in page:
        line = '\f' + line
    if i in column:
        line = '\v' + line
    lines.append(line)
open(os.path.join(out, v + '.txt'), 'w').write('\n'.join(lines))
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
  case $v in
    colone | noteruled | notefirst | notewidths | notenarrow | huge* | tall | taller | mid* | keepa* | keepf* | keepe*) options=() ;;
    colpage | notethree) options=(--columns 3) ;;
    bands) options=(--columns 2 --header 'Page #' --footer '- # -') ;;
    *) options=(--columns 2) ;;
  esac
  "$HERE/target/release/examples/wnrewrite" "${options[@]}" "$SOURCES/$v.txt" "$SOURCES/$v"; rm "$SOURCES/$v.txt"
done
[ -z "${P18_FILES:-}" ] || exit 0

for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P18:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P18-$v" > /dev/null
  case $v in note*) m key Next; sleep 1; m shot "P18-$v-end" > /dev/null; m key Home ;; esac
  case $v in huge*) m key End; sleep 1; m shot "P18-$v-end" > /dev/null; m key Home ;; esac
  if [ "$v" = notethree ]; then
    m menu 382 9 382 59; sleep 1; m shot "P18-$v-view" > /dev/null; m key alt+d; sleep 1
  fi
  if "$H/printps" "P18 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
