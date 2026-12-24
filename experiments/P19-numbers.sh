#!/bin/bash
# P19: the room the numbers of notes and pages take, of one digit and of more. Each variant is a
# document in Geneva 12, written by WriteThen's writer onto the shared volume, opened in a fresh
# WriteNow, photographed and printed to PostScript ($WRITETHEN_LAB/docs/P19/<v>.ps):
#   refbreaks  24 lines "Line 001" with a footnote reference at the end, the rulers' right ends from
#              64 to 87 points right of the left one: where each line breaks
#   refdown    the same from 78 down to 55
#   refplaces  24 lines "Line 001", a reference, " tail", right-aligned and centred in turn, and so
#              their notes "Note"
#   pages      100 lines with the header "Page #" and the footer "- # -", from page 98
#   pagebreaks 24 lines "Line 001" with the page number field behind it, the right ends from 55 to 78,
#              then "Line 025", the field and " tail" right-aligned and centred
#   pagewide   the same from page 98
# Nothing is saved. Give variant names to run only those. P19_FILES=1 only writes the documents, into
# $WRITETHEN_LAB/sources/P19; one that is there already is taken as it is.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P19
SHARED=$LAB/shared/P19
SOURCES=$LAB/sources/P19
m() { "$H/m" "$@"; }

VARIANTS=${*:-refbreaks refdown refplaces pages pagebreaks pagewide}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
for v in $VARIANTS; do
  [ -n "${P19_FILES:-}" ] || [ ! -s "$SOURCES/$v" ] || continue
  (cd "$HERE/core" && cargo build -q --release --example wnrewrite)
  "$PY" - "$SOURCES" "$v" <<'PYEOF'
import os, sys
out, v = sys.argv[1], sys.argv[2]
end = lambda points: 'end=%.5f|' % (1 + points / 72)
page = '\ue010'
line = {
    'refbreaks': lambda i: end(63 + i) + 'Line %03d^Note' % i,
    'refdown': lambda i: end(79 - i) + 'Line %03d^Note' % i,
    'refplaces': lambda i: ('right', 'center')[i % 2] + '|Line %03d^{%s}Note^^ tail' % (i, ('right', 'center')[i % 2]),
    'pages': lambda i: 'Line %03d' % i,
}.get(v, lambda i: end(54 + i) + 'Line %03d' % i + page if i < 25 else ('right', 'center')[i % 2] + '|Line %03d' % i + page + ' tail')
count = {'pages': 100, 'pagebreaks': 26, 'pagewide': 26}.get(v, 24)
open(os.path.join(out, v + '.txt'), 'w').write('\n'.join(map(line, range(1, count + 1))))
open(os.path.join(out, '.finf', v), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
  options=()
  case $v in
    pages) options=(--start 98 --header 'Page #' --footer '- # -') ;;
    pagewide) options=(--start 98) ;;
  esac
  "$HERE/target/release/examples/wnrewrite" ${options[@]+"${options[@]}"} "$SOURCES/$v.txt" "$SOURCES/$v"
  rm "$SOURCES/$v.txt"
done
[ -z "${P19_FILES:-}" ] || exit 0
for v in $VARIANTS; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"; cp "$SOURCES/.finf/$v" "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:P19:$v"
  sleep 3
  m move 790 590; sleep 0.3; m shot "P19-$v" > /dev/null
  if "$H/printps" "P19 $v.ps" "$OUT/$v.ps"; then echo "$v printed"; else echo "$v: no PostScript"; fi
done
"$H/wn" stop > /dev/null
