#!/bin/bash
# L12: how far italic text may reach in a line. In L11 italic lines broke some pixels before
# the margin. Documents that WriteThen wrote, opened after a fresh boot and saved as "Text with
# line breaks" ($WRITETHEN_LAB/docs/L12/<v>.txt): each line's width and its width with the next
# word show between which numbers the limit lies.
#   italic   350 words in each of 24 italic formats
#   mixed    350 words in seven formats, every second word italic, then three and three, then
#            only the first of eight
#   italicf mixedf   the same with Fractional Widths on
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L12
SHARED=$LAB/shared/L12
SOURCES=$LAB/sources/L12
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import random, sys
words = ('the quick brown fox jumps over lazy dog Alpha Bravo charlie delta echo foxtrot golf hotel India '
         'juliet Kilo lima mike November oscar papa Quebec romeo sierra tango uniform Victor whiskey xray '
         'yankee zulu while wizards mix 12 34 567 89, vex my box; Why? (Yes!) A. We Wax It').split()
italic = [f'Geneva {n} italic' for n in (9, 10, 12, 14, 17, 18, 20, 24, 36)]
italic += [f'Times {n} italic' for n in (9, 12, 14, 18, 24, 36)]
italic += [f'Helvetica {n} italic' for n in (12, 18, 24)] + ['Courier 12 italic', 'Courier 18 italic']
italic += ['New York 12 italic', 'New York 18 italic', 'Geneva 12 bold italic', 'Times 12 bold italic']
mixed = ['Geneva 9', 'Geneva 12', 'Geneva 18', 'Geneva 24', 'Times 12', 'Times 18', 'Helvetica 14']
dice = random.Random('L12')
text = lambda: [dice.choice(words) for _ in range(350)]
with open(sys.argv[1] + '/italic.txt', 'w') as out:
    out.write('\n'.join(f'{f}|' + ' '.join(text()) for f in italic))
def mark(ws, on, off):
    groups = [ws[i:i + on + off] for i in range(0, len(ws), on + off)]
    return ' '.join('<italic|' + ' '.join(g[:on]) + '>' + ''.join(' ' + w for w in g[on:]) for g in groups)
with open(sys.argv[1] + '/mixed.txt', 'w') as out:
    out.write('\n'.join(f'{f}|' + mark(text(), *g) for f in mixed for g in ((1, 1), (3, 3), (1, 7))))
PY
R=$HERE/target/release/examples/wnrewrite
"$R" "$SOURCES/italic.txt" "$SOURCES/italic"
"$R" --fractional "$SOURCES/italic.txt" "$SOURCES/italicf"
"$R" --marks "$SOURCES/mixed.txt" "$SOURCES/mixed"
"$R" --marks --fractional "$SOURCES/mixed.txt" "$SOURCES/mixedf"
for v in ${*:-italic mixed italicf mixedf}; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L12:$v" > /dev/null; sleep 4
  m move 790 590; sleep 0.3; m shot "L12-$v" > /dev/null
  "$H/savedoc" "L12 $v t" "$OUT/$v.txt" textlb > /dev/null || echo "$v: no text"
  echo "$v done"
done
"$H/wn" stop > /dev/null
