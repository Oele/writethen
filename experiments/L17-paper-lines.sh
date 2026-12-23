#!/bin/bash
# L17: many small questions about lines at once. WriteThen writes a document of short paragraphs,
# WriteNow opens it and prints it to PostScript, where the place of every stretch of text can be
# read ($WRITETHEN_LAB/docs/L17/<v>.ps, the document itself <v>.wn). Each variant once:
#   signs    76 paragraphs with a sign inside a word that crosses the right margin: may the
#            line break after it, or before it?
#   align    centred, right-aligned and justified lines with odd widths, with spaces at the
#            start and the end, with tabs
#   tabs     centre, right and decimal stops: signs a decimal stop may take, text that goes on
#            to a second line, stops beyond the indents, a tab after a space at a line's end
#   fonts    lines that mix fonts and sizes
#   edges    words before hyphens, dashes, spaces and tabs that end around the right margin
#   wide     signs again, those too wide for signs' lines
#   halves   indents and stops on sixteenths of an inch, half pixels, in every alignment
#   tabs2    text at centre, right and decimal stops that breaks; hanging indents as stops
#   align2   centred and right-aligned tabs in other fonts, spaces past the margin
#   italics  italic text before tabs, at stops, centred and right-aligned
#   breaks   more ends around the right margin: at tabs after spaces, at the paragraph's end;
#            long words after tabs; tabs without a stop
#   justify  justified lines with tabs, hyphens, italics, non-breaking spaces
#   tabs3    long words after spaces and tabs where there is a stop; centred tabs at the margin
#   heights  spaces, tabs and marks in larger fonts at the start, in the middle and at the end
#            of lines
#   more     the first of the spaces a line ends with in a font of its own; tabs in a row;
#            hyphens in a row
#   spaces   a line that ends with a space in another font, size and style than its text
#   slants   italic text at the end of a line and before tabs, to be read in the window
#   f-X      X's document with Fractional Widths on, for any of the above
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/L17
SHARED=$LAB/shared/L17
SOURCES=$LAB/sources/L17
m() { "$H/m" "$@"; }
VARIANTS=${*:-signs align tabs fonts edges wide halves tabs2 align2 italics breaks justify tabs3 heights more spaces slants f-align f-tabs f-halves f-tabs2 f-italics}
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
"$PY" - "$SOURCES" <<'PY'
import sys
out = sys.argv[1]
def write(name, lines):
    open(f"{out}/{name}.txt", "w", encoding="utf-8").write("\n".join(lines))
# 400 pixels in Geneva 12; the word after it crosses the margin at 468.
long = "The quick brown fox jumps over the lazy dog and then runs off home, "
signs = "!\"#$%&'()*+,-./:;<=>?@[\\]_`{|}~" + "–—…•“”‘’«»°·¡¿©®™†‡§¶±≤≥¥µ÷≠∞"
words = [f"aaaa{s}bbbbbbbbbbbb" for s in signs]
words += ["aaaa1-2bbbbbbbbbb", "aaaa--bbbbbbbbbbb", "aaaa -bbbbbbbbbbbb", "aaaa(bbb)cccccccc", "aaaa.-.bbbbbbbbbb",
          "aaaa-,bbbbbbbbbbb", "aaaa-)bbbbbbbbbbb", "aaaa—,bbbbbbbbbb", "a-aa/bbbbbbbbbbbb", "aaaa- bbbbbbbbbbb",
          "aaaaé-ébbbbbbbbbb", "aaaa1–2bbbbbbbbbb"]
write("signs", [long + w for w in words])
many = "alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike november oscar papa quebec"
lines = []
for how in ("center", "right"):
    lines += [f"{how}|{t}" for t in ("i", "ii", "Alpha", "Alpha b", "Alpha   ", "   Alpha", "Alpha bravo\tcharlie", "\tAlpha",
                                     "Alpha\t", many, many.replace("juliet", "julieta"), many.replace("juliet", "juliet  "),
                                     many.replace("hotel", "hot\tel"))]
    lines += [f"{how} left=2 first=2.5 end=6|{many}", f"{how} left=2 first=1.5 end=5.9|{many}"]
lines += [f"justify|{t}" for t in (many + " " + many, many.replace("delta", "del\tta"), many.replace("hotel india", "hotel\tindia "),
                                   many.replace("juliet ", "juliet   "), "Alpha\t" + many, "  " + many)]
lines += [f"justify left=2 first=2.5 end=6|{many}"]
write("align", lines)
d = "tabs=d3"
lines = [f"{d}|\t{t}" for t in ("1234.56", "1234,56", "12.34.56", "12,345.67", "$1.50 each", "abc.def", "v1.2", "-5.0%", "(12.5)",
                               "12", "12 34.5", "Mr. 12.5", ".5", "5.", "12.5\tX")]
lines += [f"tabs={k}3|\t{many}" for k in "crd"]
lines += [f"tabs={k}3,l6|\talpha bravo\tcharlie delta echo foxtrot golf hotel india juliet kilo" for k in "crd"]
lines += [f"tabs={k}7.5|\tAlpha bravo" for k in "lcrd"] + [f"tabs={k}7.8|\tAlpha bravo" for k in "lcrd"]
lines += [f"tabs={k}7.3|\tAlpha bravo" for k in "lcrd"]
lines += ["tabs=l0.5,l2 left=1.5 first=1.5|Alpha\tbravo", "tabs=l2 left=3 first=1|Alpha\tbravo\tcharlie",
          "tabs= left=3 first=1|Alpha\tbravo", "tabs=|Alpha\tbravo", "tabs=c1.2|\tAlpha bravo", "tabs=r1.2|\tAlpha bravo"]
lines += [long + "aaaa \tbbbb", long + "aaaaaa \tbbbb", long + "aaaaaaaa \tbbbb", long + "\tbbbb cccc", long + "aaaa\tbbbb",
          "tabs=r7.5|Alpha\tbravo " + many]
write("tabs", lines)
lines = []
fonts = ("Geneva 12", "Times 12", "Geneva 24", "Times 24", "Helvetica 14", "New York 18", "Monaco 9", "Courier 14", "Chicago 12")
for a in fonts:
    for b in fonts:
        if a != b:
            lines.append(f"{a}|Alpha <{b}|bravo> charlie")
            lines.append(f"{a}|Alpha <{b}|bravo>")
write("fonts", lines)
lines = []
at = lambda px: f"{px / 72:.6f}"  # inches, from pixels
for text, width in (("alpha bravo-charlie delta", 78), ("alpha bravo—charlie delta", 80), ("alpha bravo\u00adcharlie delta", 78),
                    ("alpha bravo charlie delta", 71), ("alpha bravo  charlie delta", 75), ("alpha bravo\tcharlie", 71),
                    ("alphabravocharliedelta", 81), ("alpha bravo -charlie delta", 82), ("alpha bravo- charlie", 78)):
    lines += [f"end={at(72 + width + d)}|{text}" for d in (-3, -2, -1, 0, 1, 2, 3)]
write("edges", lines)
short = long[:long.index("runs")]
lines = [short + f"aaaa{s}bbbbbbbbbbbb" for s in "%&@—…•©®™‡§¶+=<>~?/"]
lines += [short + f"aaaa bbbb{s}cc{s}dd cccccccccccc" for s in ".,:;!?)("]
write("wide", lines)
lines = []
for how in ("left", "center", "right", "justify"):
    how = "" if how == "left" else how + " "
    for left, first, end in ((1.0625, 1.0625, 7.4375), (1.125, 1.0625, 7.3125), (1.0625, 1, 7.5), (1, 1, 7.4375)):
        lines.append(f"{how}left={left} first={first} end={end}|{many}")
        lines.append(f"{how}left={left} first={first} end={end}|Alpha b")
for k in "lcrd":
    lines += [f"tabs={k}{stop}|\t{t}" for stop in (3.0625, 3.125, 3.1875) for t in ("Alpha", "Alpha b", "12.5", "Alpha bravo")]
lines += [f"left=1.0625 first=1.0625 tabs={k}3.0625|\tAlpha\tb" for k in "lcrd"]
write("halves", lines)
lines = [f"tabs={k}{stop}|\t{many}" for k in "crd" for stop in (2, 4, 6, 7, 7.25)]
lines += [f"tabs={k}{stop}|Alpha\tbravo\tcharlie" for k in "crd" for stop in (7.25, 7.4, "2,l2.2", "2,l2.6", "2,r2.6", "1.6,c1.8,l4")]
lines += [f"tabs=d{stop}|\t{t}" for stop in (7, 7.3, 7.45) for t in ("12.3456789", "1234567.8", "12.3 45 67 89")]
for t in ("Alpha\tbravo\tcharlie\tdelta", "Alpha\t" + many, "\tAlpha"):
    lines += [f"{r}|{t}" for r in ("tabs=l4 left=3 first=1", "tabs=l3 left=3 first=1", "tabs=c3 left=3 first=1", "left=1.05 first=1",
                                  "tabs=l0.5,l4 left=1 first=2", "justify tabs=l4 left=3 first=1", "right left=3 first=1")]
lines += [f"tabs={k}4|\talpha   {t}" for k in "crd" for t in ("", "\tbravo", "\t")]
lines += ["tabs=r4|\t" + many + "   \tx", "justify tabs=r4|\talpha bravo\tcharlie " + many, "justify tabs=r7.5|alpha\tbravo " + many]
write("tabs2", lines)
lines = []
for how in ("center", "right"):
    lines += [f"{how}|Alpha<{f}|\t>bravo" for f in ("Times 24", "Monaco 9", "Geneva 12 bold", "Chicago 12")]
    lines += [f"{how} end=3|Alpha bravo charlie" + " " * n for n in (0, 1, 2, 3, 4, 5, 6, 10, 40)]
    lines += [f"{how} end=3|Alpha bravo charlie" + " " * n + "delta" for n in (1, 2, 5, 40)]
    lines += [f"{how} end=3|Alpha bravo charlie" + t for t in ("\t", "\tdelta", "\t\tdelta", " \tdelta", "\t delta")]
    lines += [f"{how} end=3|Alphabravocharliedeltaecho", f"{how}|", f"{how}| ", f"{how} left=2 first=3|Alpha"]
write("align2", lines)
lines = []
i = "<italic|alpha>"
for how in ("", "center ", "right "):
    lines += [f"{how}tabs=l3,c5|{t}" for t in (i, i + " ", i + "\tbravo", i + "\t<italic|bravo>", "Alpha\t" + i, f"\t{i}\t{i}",
                                              i + " <italic|bravo>", i + "-bravo", "Alpha " + i + " bravo")]
for k in "crd":
    lines += [f"tabs={k}3|\t{t}" for t in (i, "Alpha " + i, i + " bravo", i + "\tbravo", "<italic|12>.5", "<italic|12.5>", "12<italic|.5>")]
for d in range(0, 9):
    lines.append(f"end={at(72 + 33 + d)}|<italic|alpha> bravo")
    lines.append(f"end={at(72 + 33 + d)}|<italic|alpha>\tbravo")
write("italics", lines)
lines = []
for text, width in (("alpha bravo \tcharlie", 71), ("alpha bravo  \tcharlie", 71), ("alpha bravo", 71), ("alpha bravo ", 71),
                    ("alpha bravo-", 78), ("alpha bravo\t", 71), ("alpha bravo-\tcharlie", 78), ("alpha bravo\u00ad", 78),
                    ("alpha brav\u00ado charlie", 71), ("alpha bravo- \tcharlie", 78)):
    lines += [f"end={at(72 + width + d)}|{text}" for d in (-1, 0, 1, 3, 4, 5, 7, 8, 9)]
word = "supercalifragilisticexpialidocious"
for how in ("", "center ", "right ", "justify "):
    lines += [f"{how}end={end}|{t}{word} alpha" for end in (3, 4)
              for t in ("Alpha bravo\t", "Alpha bravo \t", "Alpha bravo\t ", "Alpha\tbravo ", "Alpha \t \t", "Alpha-\t")]
for t in ("Alpha\tbravo\tcharlie", "Alpha\t", "\t", "\t\tAlpha", "Alpha\t\tbravo", "Alpha\t\t\tbravo", "Alpha \t bravo"):
    lines += [f"{r}|{t}" for r in ("tabs= left=3 first=1", "tabs=", "tabs=l7.8", "tabs=l3", "tabs=l2,l3 left=1 first=2.5", "tabs=r7.5")]
lines += ["Alpha" + " " * n + "bravo" for n in (100, 200, 400)]
lines += [f"end=3|alpha bravo charlie<{f}| >delta" for f in ("Geneva 24", "Times 24", "Times 9")]
lines += [f"end=3|alpha bravo charlie<{f}|\t>delta" for f in ("Geneva 24", "Times 24")]
write("breaks", lines)
nb = "\u00a0"
lines = [f"justify{r}|{t} {many}" for r in ("", " left=3 first=1", " tabs=c4,r6")
         for t in ("Alpha\tbravo", "Alpha bravo\tcharlie delta\t", f"alpha{nb}bravo charlie", i + " bravo " + i, "\t",
                   "alpha   bravo", "Alpha \t bravo")]
lines += [f"justify|{many.replace('juliet', w)}" for w in (i, "juliet<italic| >", "ju-liet", "ju\u00adliet", "ju—liet", "juliet\t", f"juliet{nb}{nb}")]
for d in range(0, 80, 5):
    lines.append(f"justify end={at(490 + d)}|{many.replace('juliet', i).replace('india', 'in-dia')} {many}")
write("justify", lines)
lines = []
for how in ("", "justify ", "center ", "right "):
    for stops in ("l2.5", "r3.5", "c3"):
        lines += [f"{how}tabs={stops} end=4|{t}{word} alpha" for t in
                  ("Alpha b \t", "Alpha b\t", "Alpha b\t ", "Alpha b \t ", "Alpha b \tbravo ", "Alpha b\tbravo ", "Alpha b-\t")]
for how in ("center", "right"):
    for t in ("alpha bravo\tcharlie", "alpha bravo \tcharlie", "alpha bravo\t charlie", "alpha bravo\t"):
        lines += [f"{how} end={at(72 + 71 + d)}|{t}" for d in range(-1, 10)]
write("tabs3", lines)
lines = []
for f in ("Geneva 24", "Times 24", "Helvetica 24", "Times 18", "New York 18", "Geneva 18", "Times 9", "Geneva 12 raised"):
    for t in ("alpha bravo charlie<{f}| >delta", "alpha bravo charlie <{f}| >delta", "alpha bravo charlie<{f}| > delta", "alpha<{f}| >bravo",
              "<{f}| >alpha", "alpha<{f}| >", "alpha bravo charlie delta<{f}| >", "alpha bravo charlie<{f}|\t>delta", "<{f}|alpha> bravo charlie delta",
              "alpha bravo charlie <{f}|delta>"):
        lines.append("end=3|" + t.replace("{f}", f))
write("heights", lines)
lines = []
for a, b in (("Helvetica 14", "Times 24"), ("Times 12", "Geneva 24"), ("Geneva 12", "Times 24 bold"), ("Times 24", "Geneva 12"),
             ("Geneva 12", "Times 24 outline"), ("Geneva 12 italic", "Times 24"), ("Monaco 9", "Geneva 24"), ("Geneva 24", "Times 30")):
    for t in ("alpha bravo charlie<{b}| >delta", "alpha bravo charlie<{b}|  >delta", "alpha bravo charlie<{b}|   >delta",
              "alpha bravo charlie<{b}| ><Helvetica 18| >delta", "alpha bravo<{b}| ><{b}|charlie> delta", "alpha bravo charlie<{b}| delta>",
              "alpha <Palatino 14|bravo charlie><{b}| >delta", "alpha bravo char-<{b}|lie> delta", "alpha bravo charlie<{b}| >\tdelta"):
        lines.append(f"{a} end=3|" + t.replace("{b}", b))
    lines.append(f"{a} center end=3|alpha bravo charlie<{b}| >delta")
for how in ("", "center "):
    lines += [f"{how}tabs=l2.2,l2.4,l2.6,l2.8 end={end}|{t}{word} alpha" for end in (3, 4)
              for t in ("Alpha \t\t", "Alpha\t \t", "Alpha \t \t ", "Alpha\t\t ", "Alpha\t\t", "Alpha \t\t ")]
for t in ("alpha bravo--charlie", "alpha bravo- -charlie", "alpha bravo\u00ad\u00adcharlie", "alpha bravo\u00ad-charlie", "alpha bravo-\u00adcharlie",
          "alpha bravo\u00ad charlie", "alpha bravo—-charlie", "alpha bravo-—charlie"):
    lines += [f"end={at(72 + 78 + d)}|{t}" for d in range(-8, 13, 1)]
lines += ["alpha " + s * 100 for s in "-—\u00a0_"] + ["-" * 300]
write("more", lines)
lines = []
for a in ("", "Helvetica 12", "Helvetica 14", "Geneva 14", "Times 14", "Geneva 12 bold"):
    for b in ("Times 24", "Times 24", "Times 24 bold", "Helvetica 24", "Times 18", "Palatino 18", "Geneva 24", "Geneva 18 bold", "Times 14", "24", "bold 24"):
        lines += ["alpha", f"{a + ' ' if a else ''}end=3|alpha bravo charlie<{b}| >delta bravo"]
write("spaces", lines)
i = "<italic|charlie>"
lines = [f"{how}end=3|{t}" for how in ("center ", "right ", "justify ")
         for t in (f"alpha bravo {i} delta echo", f"alpha bravo {i}<italic| >delta echo", f"alpha bravo {i}\tdelta echo", f"alpha bravo {i}-delta echo")]
lines += [f"tabs={k}4.5 end=5|\t{t}" for k in "crd" for t in (f"alpha {i} delta", f"alpha {i}\tdelta")]
write("slants", lines)
PY
for v in $VARIANTS; do
  marks=; case ${v#f-} in fonts|align2|italics|breaks|justify|heights|more|spaces|slants) marks=--marks;; esac
  case $v in f-*) marks="$marks --fractional";; esac
  "$HERE/target/release/examples/wnrewrite" $marks "$SOURCES/${v#f-}.txt" "$SOURCES/$v"
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  cp "$SOURCES/$v" "$SHARED/$v"
  printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$v"; head -c 22 /dev/zero >> "$SHARED/.finf/$v"
  "$H/opendoc" "Unix:L17:$v"; sleep 2
  m move 790 590; sleep 0.5; m shot "L17-$v" > /dev/null
  "$H/printps" "L17 $v.ps" "$OUT/$v.ps"
  cp "$SOURCES/$v" "$OUT/$v.wn"
  echo "$v printed"
done
"$H/wn" stop > /dev/null
