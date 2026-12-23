#!/bin/bash
# V2d: documents with a header, a footer and a footnote made in WriteNow itself, saved, so
# that their files can be compared with those WriteThen's writer makes (V2c found Header/Footer
# View enabled only in the former). Variants, each in a new document after "Line one", Return,
# "Line two":
#   hf     Insert New Header (⇧⌘H), "Head", Document View (⌘D), Insert New Footer (⇧⌘F),
#          "Foot", Document View
#   header Insert New Header, "Head", Document View
#   note   Insert New Footnote (⇧⌘N), "Note", Document View
#   plain  nothing more
# Each is saved to docs/V2d/<variant>.wn, with a photograph of its View menu (V2d-<variant>-menu)
# before saving. Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/V2d
m() { "$H/m" "$@"; }
VIEW="382 9"
ONLY=" $* "
variant() {
  local c name=$1; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  m new
  m type 'Line one'; m key Return; m type 'Line two'; sleep 0.5
  for c in "$@"; do eval "$c"; sleep 0.5; done
  m move 790 590; sleep 0.3; m hold $VIEW "V2d-$name-menu" > /dev/null; sleep 0.5
  m move 790 590; sleep 0.5
  "$H/savedoc" "V2d $name" "$OUT/$name.wn" > /dev/null
  m close
  echo "$name saved"
}

mkdir -p "$OUT"
"$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
m close
variant plain
variant header 'm key shift+alt+h; sleep 2' 'm type Head' 'm key alt+d; sleep 2'
variant hf 'm key shift+alt+h; sleep 2' 'm type Head' 'm key alt+d; sleep 2' \
  'm key shift+alt+f; sleep 2' 'm type Foot' 'm key alt+d; sleep 2'
variant note 'm key shift+alt+n; sleep 2' 'm type Note' 'm key alt+d; sleep 2'
"$H/wn" stop > /dev/null
