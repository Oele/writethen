#!/bin/bash
# P1: where WriteNow ends a page, and how it stores a long main text. Writes generated texts
# as WriteNow documents (WriteThen's writer, which F6 tests; WriteNow cannot import a text file
# from the shared volume: "A nonexistent file path was specified") to the Mac's shared volume
# ("Unix"), opens each in WriteNow with File > Open, changes the size of all text for some
# variants, prints it to a PostScript file (harness/printps), which shows every page's lines,
# and saves the document as WriteNow; both go to $WRITETHEN_LAB/docs/P1/<variant>.ps and
# .wn. Give variant names as arguments to run only those.
#
#   lines100           100 one-line paragraphs "Line 001" to "Line 100" in the text's own font
#   lines100-9 ... -24 the same, all text set to 9, 10, 14, 18 or 24 point
#   para               one paragraph of 600 words (about 50 lines)
#   lines1000          1000 one-line paragraphs: does WriteNow split a long text without pages?
#   longpara           one paragraph of 3000 words
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/P1
SHARED=$LAB/shared/P1
SOURCES=$LAB/sources/P1
m() { "$H/m" "$@"; }
k() { local key; for key in "$@"; do m key "$key"; sleep 0.25; done; }
size() { k alt+a; m menu 293 9 320 "$1"; sleep 2; }   # all text to the Size menu item at row y

ONLY=" $* "
variant() {
  local name=$1 file=$2 c; shift 2
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  # A fresh WriteNow for each document: after one opened from the shared volume was closed,
  # WriteNow was gone (and left a Clipboard-1 file as after a crash). The document is never
  # closed; the next start throws the disk away.
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  # WriteNow removed lines100 from the shared volume during the first variant (twice; not yet
  # understood), so every variant starts from a fresh copy and the log lists the folder.
  cp "$SOURCES/$file" "$SHARED/$file"; cp "$SOURCES/.finf/$file" "$SHARED/.finf/$file"
  "$H/opendoc" "Unix:P1:$file"
  sleep 4
  echo "$name opened: $(cd "$SHARED" && ls -A | tr '\n' ' ')"
  for c in "$@"; do eval "$c"; sleep 0.3; done
  m move 790 590; sleep 0.3; m shot "P1-$name" > /dev/null
  "$H/printps" "P1 $name.ps" "$OUT/$name.ps" || echo "$name: no PostScript"
  echo "$name printed: $(cd "$SHARED" && ls -A | tr '\n' ' ')"
  if "$H/savedoc" "P1 $name" "$OUT/$name.wn" > /dev/null; then
    echo "$name saved: $(cd "$SHARED" && ls -A | tr '\n' ' ')"
  else
    m shot "P1-$name-notsaved" > /dev/null; echo "$name: not saved (see shot P1-$name-notsaved)"
  fi
  echo "$name done"
}

mkdir -p "$OUT" "$SHARED/.finf" "$SOURCES/.finf"
"$PY" - "$SOURCES" <<'PYEOF'
import os, sys
out = sys.argv[1]
words = ('alpha bravo charlie delta echo foxtrot golf hotel india juliet kilo lima mike '
         'november oscar papa quebec romeo sierra tango uniform victor whiskey xray yankee '
         'zulu').split()
def prose(n):
    return ' '.join(words[(i * 7) % len(words)] + ('.' if i % 9 == 8 else '') for i in range(n))
files = {
    'lines100': '\r'.join('Line %03d' % i for i in range(1, 101)),
    'para': prose(600),
    'lines1000': '\r'.join('Line %04d' % i for i in range(1, 1001)),
    'longpara': prose(3000),
}
for name, text in files.items():
    open(os.path.join(out, name + '.txt'), 'w').write(text.replace('\r', '\n'))
    open(os.path.join(out, '.finf', name), 'wb').write(b'nX^2nX^n' + b'\x01\x00' + b'\0' * 22)
PYEOF
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
for f in "$SOURCES"/*.txt; do
  "$HERE/target/release/examples/wnrewrite" "$f" "${f%.txt}"; rm "$f"
done

"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant lines100 lines100
variant lines100-9 lines100 'size 27'
variant lines100-10 lines100 'size 43'
variant lines100-14 lines100 'size 75'
variant lines100-18 lines100 'size 91'
variant lines100-24 lines100 'size 107'
variant para para
variant lines1000 lines1000
variant longpara longpara
"$H/wn" stop > /dev/null
