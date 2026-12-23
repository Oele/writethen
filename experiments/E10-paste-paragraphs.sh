#!/bin/bash
# E10: what comes along when paragraphs are pasted, in the same document and in another one.
# The sources are documents WriteThen wrote (rulers) and WriteNow's own from other experiments:
#   rulers   "Alpha one"; "Bravo two", centred; "Charlie three", right-aligned; "Delta four",
#            its left indent at 2 inches; "Echo five": Geneva 12, a line each
#   styled   ST4b's source: "Source" in a paragraph style of its own, Imported, of 18 points
#   keyed    ST4's cmdkey: two paragraphs in Paragraph Style-1, of 18 points
#   usual    ST4's nextuse: "Alpha" in Paragraph Style-1, "Bravo" in Header Style
#   chars    ST4's addchar: two words in Character Style-1, 18 points bold italic
# Each variant once after a fresh boot: the source is opened, text is copied and pasted, "#" is
# typed where the insertion point then is, and the document saved as docs/E10/<v>.wn, with a
# picture (E10-<v>). docs/E10/<v>.log has the steps; its lines "opendoc" and "new" say which
# document they are in.
#   part triple tripleend triplemid two all    in rulers, pasted in "Echo five": from "Al|pha"
#            to "Char|lie" in the word's middle; "Bravo two" by a triple click, at the start, at
#            the end and in the middle; "Bravo two" to "Charlie three" with their marks at the
#            start; all of the text at the end
#   tripleempty   "Bravo two" by a triple click, in an empty paragraph after "Alpha one"
#   cutpart  part with Cut
#   broken   "Alpha", a page break, "Bravo" typed, all of it pasted at the end
#   kept     "Alpha" and "Bravo", both kept on the same page, pasted after "Own", which is not
#   indented from "Al|pha" to "Bra|vo", pasted in the middle of "Delta"
#   usualpart usualword wordup   in usual, from "Al|pha" to "Bra|vo", pasted at the end; the
#            word "Alpha" pasted after "Bravo", and "Bravo" after "Alpha"
#   o...     the same copied, then pasted in a new document: opart, otriple, oall in an empty
#            one; opartmid, oallmid in "Xray yankee", at its start: the new window stood 10
#            pixels lower there, and the click before "yankee" came above the text
#   ostyled okeyed ousual ochars     all of those sources, in an empty document; with "mid"
#            after the name before "yankee"
#   oclash   keyed, in a document with a Paragraph Style-1 of its own of 14 points
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
OUT=$LAB/docs/E10
SHARED=$LAB/shared/E10
SOURCES=$LAB/sources/E10
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES"
rm -f "$SHARED"/* "$SHARED"/.finf/*
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
printf '%s' $'Alpha one\ncenter|Bravo two\nright|Charlie three\nleft=2 first=2|Delta four\nEcho five' > "$SOURCES/rulers.txt"
"$HERE/target/release/examples/wnrewrite" "$SOURCES/rulers.txt" "$SOURCES/rulers"
cp "$LAB/docs/ST4b/source.wn" "$SOURCES/styled"
cp "$LAB/docs/ST4/cmdkey.wn" "$SOURCES/keyed"
cp "$LAB/docs/ST4/nextuse.wn" "$SOURCES/usual"
cp "$LAB/docs/ST4/addchar.wn" "$SOURCES/chars"
for f in rulers styled keyed usual chars; do
  # In the Mac each is there twice, under the letter typed and the next one: on a busy machine
  # the file list sometimes took the file after the one asked for.
  case $f in rulers) letters='r s';; styled) letters='a b';; keyed) letters='k l';;
    usual) letters='u v';; chars) letters='c d';; esac
  for l in $letters; do
    cp "$SOURCES/$f" "$SHARED/$l"
    printf 'nX^2nX^n\001\000' > "$SHARED/.finf/$l"
    head -c 22 /dev/zero >> "$SHARED/.finf/$l"
  done
done
open() {
  local l=${1:0:1}
  if [ "$1" = styled ]; then l=a; fi
  (unset M_LOG; "$H/opendoc" "Unix:E10:$l" > /dev/null) || echo "$name: opendoc"
  printf 'opendoc\t%s\n' "$1" >> "$M_LOG"; sleep 2
}
fresh() { m new; printf 'new\t\n' >> "$M_LOG"; sleep 1; }
ONLY=" $* "
variant() {
  local c; name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return 0; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for c in "$@"; do eval "$c" || { echo "$name: stopped at: $c"; break; }; sleep 0.6; done
  m type '#'
  sleep 0.5; unset M_LOG
  m move 790 590; sleep 0.5; m shot "E10-$name" > /dev/null
  "$H/savedoc" "E10 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
COPY='m key alt+c'
CUT='m key alt+x'
PASTE='m key alt+v; sleep 1'
ALL='m key alt+a'
PART='m drag 85 72 492 104'
TRIPLE='m tclick 295 88'
YANKEE='m type "Xray yankee"; sleep 0.5; m click 107 72; sleep 0.8; (unset M_LOG; m shot "E10-$name-before" > /dev/null)'
variant part 'open rulers' "$PART" "$COPY" 'm click 89 136; sleep 0.8' "$PASTE"
variant triple 'open rulers' "$TRIPLE" "$COPY" 'm click 73 136; sleep 0.8' "$PASTE"
variant tripleend 'open rulers' "$TRIPLE" "$COPY" 'm click 400 136; sleep 0.8' "$PASTE"
variant triplemid 'open rulers' "$TRIPLE" "$COPY" 'm click 89 136; sleep 0.8' "$PASTE"
variant tripleempty 'open rulers' "$TRIPLE" "$COPY" 'm click 400 72; sleep 0.8' 'm key Return; sleep 0.5' "$PASTE"
variant broken 'm new' 'printf "new\t\n" >> "$M_LOG"' 'm type Alpha; m key shift+alt+b; sleep 1; m type Bravo; sleep 0.5' \
  "$ALL" "$COPY" 'm key Right' "$PASTE"
variant kept 'm new' 'printf "new\t\n" >> "$M_LOG"' 'm type Alpha; m key Return; m type Bravo; sleep 0.5' "$ALL" \
  'm key shift+alt+k; sleep 1' "$COPY" 'm key Right; m key Return; m key shift+alt+a; sleep 1; m type Own' "$PASTE"
variant two 'open rulers' "$TRIPLE" 'm sclick 540 104' "$COPY" 'm click 73 136; sleep 0.8' "$PASTE"
variant all 'open rulers' "$ALL" "$COPY" 'm click 400 136; sleep 0.8' "$PASTE"
variant cutpart 'open rulers' "$PART" "$CUT" 'm click 89 104; sleep 0.8' "$PASTE"
variant indented 'open rulers' 'm drag 85 72 300 88' "$COPY" 'm click 163 120; sleep 0.8' "$PASTE"
variant usualpart 'open usual' 'm drag 90 76 310 100' "$COPY" 'm click 500 100; sleep 0.8' "$PASTE"
variant usualword 'open usual' 'm dclick 90 76' "$COPY" 'm click 500 100; sleep 0.8' "$PASTE"
variant wordup 'open usual' 'm dclick 307 100' "$COPY" 'm click 400 76; sleep 0.8' "$PASTE"
variant opart 'open rulers' "$PART" "$COPY" 'fresh' "$PASTE"
variant opartmid 'open rulers' "$PART" "$COPY" 'fresh' "$YANKEE" "$PASTE"
variant otriple 'open rulers' "$TRIPLE" "$COPY" 'fresh' "$PASTE"
variant oall 'open rulers' "$ALL" "$COPY" 'fresh' "$PASTE"
variant oallmid 'open rulers' "$ALL" "$COPY" 'fresh' "$YANKEE" "$PASTE"
for s in styled keyed usual chars; do
  variant "o$s" "open $s" "$ALL" "$COPY" 'fresh' "$PASTE"
  variant "o${s}mid" "open $s" "$ALL" "$COPY" 'fresh' "$YANKEE" "$PASTE"
done
variant oclash 'open keyed' "$ALL" "$COPY" 'fresh' \
  'm type Own; m submenu 200 9 240 123 410 123; sleep 1; m menu 293 9 320 75; sleep 0.8; m key Return; sleep 1.5' \
  'm key Right; m key Return; m type Below; sleep 0.8' "$PASTE"
"$H/wn" stop > /dev/null
