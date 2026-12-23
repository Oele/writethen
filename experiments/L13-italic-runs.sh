#!/bin/bash
# L13: where a line keeps room after italic text (L12: half the font's ascent where plain text
# follows and at the line's end). Documents that WriteThen wrote, opened after a fresh boot and
# saved as "Text with line breaks" ($WRITETHEN_LAB/docs/L13/<v>.txt).
#   runs     350 words in Geneva 12 and in Times 12, with, in turn, every second word italic
#            and the others bold italic; italic 12 and 18; italic and underlined italic; italic
#            Geneva and Times; italic outline and plain; italic shadow; raised italic; italic
#            with the space after it; only the spaces italic; bold and plain; bold italic
#   places   short lines with plain and italic text, left, centred, right and justified, and
#            after a right tab: photographed (L13-places)
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L13
SHARED=$LAB/shared/L13
SOURCES=$LAB/sources/L13
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import random, sys
words = ('the quick brown fox jumps over lazy dog Alpha Bravo charlie delta echo foxtrot golf hotel India '
         'juliet Kilo lima mike November oscar papa Quebec romeo sierra tango uniform Victor whiskey xray '
         'yankee zulu while wizards mix 12 34 567 89, vex my box; Why? (Yes!) A. We Wax It').split()
kinds = ['<italic|{a} ><italic bold|{b} >', '<italic|{a} ><italic 18|{b} >', '<italic|{a} ><italic underline|{b} >',
         '<Geneva italic|{a} ><Times italic|{b} >', '<italic outline|{a}> {b} ', '<italic shadow|{a}> {b} ',
         '<italic raised|{a}> {b} ', '<italic|{a} >{b} ', '{a}<italic| >{b} ', '<bold|{a}> {b} ',
         '<bold italic|{a}> {b} ']
dice = random.Random('L13')
with open(sys.argv[1] + '/runs.txt', 'w') as out:
    out.write('\n'.join(f'{f}|' + ''.join(k.format(a=dice.choice(words), b=dice.choice(words)) for _ in range(175)).rstrip()
                        for f in ('Geneva 12', 'Times 12') for k in kinds))
half = 'HIH HIH HIH HIH HIH HIH HIH HIH'
long = ' '.join(['HIH'] * 20)
lines = [f'{f}{a}|{t}' for f in ('Geneva 12', 'Times 18') for a in ('', ' center', ' right') for t in
         ('HIH HIH', 'HIH <italic|HIH>', '<italic|HIH> HIH', '<italic|HIH >HIH')]
lines += ['Geneva 12 rtab|\tHIH HIH', 'Geneva 12 rtab|\tHIH <italic|HIH>', 'Geneva 12 rtab|<italic|HIH>\tHIH',
          f'Geneva 12 justify|{long}', f'Geneva 12 justify|<italic|HIH> {long[4:]}', f'Geneva 12 justify|<italic|{long}>']
with open(sys.argv[1] + '/places.txt', 'w') as out:
    out.write('\n'.join(lines))
PY
for v in ${*:-runs places}; do
  "$HERE/target/release/examples/wnrewrite" --marks "$SOURCES/$v.txt" "$SOURCES/$v"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L13:$v" > /dev/null; sleep 4
  m move 790 590; sleep 0.3; m shot "L13-$v" > /dev/null
  "$H/savedoc" "L13 $v t" "$OUT/$v.txt" textlb > /dev/null || echo "$v: no text"
  echo "$v done"
done
"$H/wn" stop > /dev/null
