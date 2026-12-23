#!/bin/bash
# L14: how much wider the styles make text whose font has none of its own for them, at more
# sizes (L11: in Times and Helvetica 12 shadow adds one pixel to a character, in Geneva and
# Courier 12 two). A document that WriteThen wrote has a paragraph of 60 words in each format;
# opened after a fresh boot and saved as "Text with line breaks"
# ($WRITETHEN_LAB/docs/L14/<v>.txt).
#   times     Times and Helvetica in 9, 18, 24 and 36 points: outline, shadow, condense, extend,
#             outline and shadow together, bold and shadow together
#   symbol courier geneva palatino   those fonts in the same sizes and styles, and bold;
#             Palatino without condense
#   palcondense   Palatino condense. (With all of these in one document WriteNow said "That
#             operation can't be completed because a resulting paragraph would be too tall" when
#             it opened, twice.)
#   timesf symbolf ...   the same with Fractional Widths
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L14
SHARED=$LAB/shared/L14
SOURCES=$LAB/sources/L14
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import random, sys
words = ('the quick brown fox jumps over lazy dog Alpha Bravo charlie delta echo foxtrot golf hotel India '
         'juliet Kilo lima mike November oscar papa Quebec romeo sierra tango uniform Victor whiskey xray '
         'yankee zulu while wizards mix 12 34 567 89, vex my box; Why? (Yes!) A. We Wax It').split()
styles = ['outline', 'shadow', 'condense', 'extend', 'outline shadow', 'bold shadow']
others = [s for s in styles + ['bold'] if s != 'condense']
for name, fonts, kinds in (('times', ['Times', 'Helvetica'], styles),
                           ('symbol', ['Symbol'], styles + ['bold']),
                           ('courier', ['Courier'], styles + ['bold']),
                           ('geneva', ['Geneva'], styles + ['bold']),
                           ('palatino', ['Palatino'], others),
                           ('palcondense', ['Palatino'], ['condense'])):
    dice = random.Random('L14' + name)
    with open(f'{sys.argv[1]}/{name}.txt', 'w') as out:
        out.write('\n'.join(f'{f} {n} {s}|' + ' '.join(dice.choice(words) for _ in range(60))
                            for f in fonts for n in (9, 18, 24, 36) for s in kinds))
PY
R=$HERE/target/release/examples/wnrewrite
for v in ${*:-times symbol courier geneva palatino palcondense timesf symbolf courierf genevaf palatinof palcondensef}; do
  case $v in *f) flag=--fractional ;; *) flag= ;; esac
  "$R" $flag "$SOURCES/${v%f}.txt" "$SOURCES/$v"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L14:$v" > /dev/null; sleep 4
  m move 790 590; sleep 0.3; m shot "L14-$v" > /dev/null
  "$H/savedoc" "L14 $v t" "$OUT/$v.txt" textlb > /dev/null || echo "$v: no text"
  echo "$v done"
done
"$H/wn" stop > /dev/null
