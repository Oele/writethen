#!/bin/bash
# LD2: where a tab's leader is drawn. WriteThen writes documents of one-line paragraphs with leader tabs,
# WriteNow opens them, is photographed (LD2-<v>) and prints them to PostScript (docs/LD2/<v>.ps, the
# document itself <v>.wn). Each variant once after a fresh boot:
#   places   full stops after text of 1 to 60 pixels and before a stop at 3" to 3 1/4": what are they
#            lined up with?
#   signs    other characters: narrow, wide, a space, accents, a bullet
#   fonts    full stops in nine fonts at 12 points
#   sizes    in Geneva, Times and Helvetica from 9 to 36 points
#   styles   bold, italic, outline, shadow, condense, extend, underline, raised, and in Times
#   stops    at centre, right and decimal stops, several in a line, without a stop, in a second line,
#            at the end of the paragraph
#   aligned  centred, right-aligned and justified paragraphs
#   small    rooms of 1 to 40 pixels
#   cols     60 lines in two columns
#   starts   from every pixel of a step on: after a letter in five fonts and sizes, a "W" for a leader,
#            right at the margin; and to every pixel of a step in Times 24
#   f-X      X's document with Fractional Widths on
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/LD2
SHARED=$LAB/shared/LD2
SOURCES=$LAB/sources/LD2
m() { "$H/m" "$@"; }
VARIANTS=${*:-places signs fonts sizes styles stops aligned small cols starts f-fonts f-sizes f-stops}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import sys
out = sys.argv[1]
def write(name, lines):
    text = "\n".join(lines)
    path = f"{out}/{name}.txt"
    try:
        if open(path, encoding="utf-8").read() == text: return
    except OSError: pass
    open(path, "w", encoding="utf-8").write(text)
at = lambda px: f"{px / 72:.6f}"  # inches, from pixels
dots = "<fill=.|\t>"
write("places", [f"tabs=l3|{'i' * n}{dots}x" for n in range(1, 13)] + [f"tabs=l{at(216 + d)}|Alpha{dots}x" for d in range(0, 18)])
write("signs", [f"tabs=l4|Alpha<fill={c}|\t>x" for c in ".,:;-_=+*·•…–—~/iIlmWMe0é@"] + ["tabs=l4|Alpha<fill=space|\t>x"])
fonts = ("Geneva", "Times", "Helvetica", "New York", "Monaco", "Courier", "Chicago", "Palatino", "Symbol")
write("fonts", [f"{f} tabs=l4|Alpha{dots}x" for f in fonts] + [f"{f} tabs=l4|Alpha<fill=W|\t>x" for f in fonts])
write("sizes", [f"{f} {n} tabs=l6|Alpha{dots}x" for f in ("Geneva", "Times", "Helvetica") for n in (9, 10, 11, 13, 14, 18, 24, 30, 36)])
styles = ("bold", "italic", "outline", "shadow", "condense", "extend", "underline", "raised", "bold italic")
write("styles", [f"{f} {s} tabs=l4|Alpha{dots}x" for f in ("Geneva", "Times") for s in styles]
      + [f"tabs=l4|Alpha<{s} fill=.|\t>x" for s in styles])
lines = [f"tabs={k}4|Alpha{dots}bravo" for k in "crd"] + [f"tabs=d4|Alpha{dots}12.50"]
lines += [f"tabs=l3,r5,l6|Alpha{dots}bravo{dots}charlie{dots}x", f"tabs=r3|{dots}bravo", f"tabs=r3|{dots}bravo\tx", "tabs=|Alpha" + dots,
          f"tabs=|Alpha{dots}bravo", f"tabs=l3|Alpha{dots}", f"tabs=r7.5|Alpha{dots}12", f"left=2 first=1 tabs=l1.2|Alpha{dots}x"]
lines += [f"tabs=l2,l5|{dots}{dots}x", f"tabs=l2,l5|{dots}\t{dots}x", f"tabs=r5|{'alpha bravo charlie delta echo ' * 3}{dots}12",
          f"left=2 first=2 tabs=l5|{dots}x", f"tabs=l3,l5|Alpha{dots}<Times 24 fill=.|\t>x", f"tabs=l5|Alpha<Times 24 fill=.|\t>x",
          f"tabs=l5|<italic|Alpha>{dots}x", f"tabs=l5|Alpha<italic fill=.|\t>x", f"tabs=l5|Alpha <fill=.|\t> x"]
write("stops", lines)
lines = [f"{how} tabs=l4|Alpha{dots}bravo" for how in ("center", "right", "justify")]
lines += [f"{how} tabs=r5|{'alpha bravo charlie delta echo ' * 3}{dots}12 foxtrot golf hotel india juliet kilo lima" for how in ("center", "right", "justify")]
write("aligned", lines)
write("small", [f"tabs=l{at(102 + d)}|Alpha{dots}x" for d in range(1, 34)])
write("cols", [f"tabs=l{at(200 + d % 7)}|Alpha {d}{dots}x" for d in range(1, 61)])
lines = []
for how, step, text in (("Geneva 12", 15, "x"), ("Geneva 24", 30, "x"), ("Times 24", 24, "x"), ("Helvetica 18", 18, "x"),
                        ("Geneva 9", 10, "x"), ("Times 12 bold", 13, "x"), ("Geneva 12", 15, "")):
  lines += [f"{how} left={at(72 + d)} first={at(72 + d)} tabs=l4|{text}{dots}x" for d in range(step)]
lines += [f"left={at(72 + d)} first={at(72 + d)} tabs=l4|x<fill=W|\t>x" for d in range(15)]
lines += [f"Times 24 tabs=l{at(288 + d)}|x{dots}x" for d in range(25)]
write("starts", lines)
PY
for v in $VARIANTS; do
  flags=--marks; case $v in f-*) flags="$flags --fractional";; cols) flags="$flags --columns 2";; esac
  "$HERE/target/release/examples/wnrewrite" $flags "$SOURCES/${v#f-}.txt" "$OUT/$v.wn"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  rm -f "$SHARED"/* "$SHARED"/.finf/*
  cp "$OUT/$v.wn" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:LD2:$v"; sleep 2
  m move 790 590; sleep 0.5; m shot "LD2-$v" > /dev/null
  "$H/printps" "LD2 $v.ps" "$OUT/$v.ps" || echo "$v: not printed"
  echo "$v done"
done
"$H/wn" stop > /dev/null
