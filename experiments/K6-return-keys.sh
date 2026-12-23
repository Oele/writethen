#!/bin/bash
# K6: Return, Tab and Delete with Shift, Option or Command held, and the numeric keypad's Enter,
# between words typed in a new document; a picture (K6-<variant>-<n>) after each and the document
# saved as docs/K6/<variant>.wn, its steps in <variant>.log. After a fresh boot each.
#   shift       "one", Shift+Return, "two", Shift+Tab, "threee", Shift+Delete, " four"
#   option      "one", Option+Return, "two", Option+Tab, "three", Enter, "four"
#   command     "one", ⌘Return, "two", ⌘Enter, "three"
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
OUT=${WRITETHEN_LAB:?}/docs/K6
m() { "$H/m" "$@"; }
ONLY=" $* "
variant() { # name, then words to type and keys (with a : before them) to press
  local name=$1 step n=0; shift
  if [ "$ONLY" != "  " ] && [[ "$ONLY" != *" $name "* ]]; then return; fi
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null
  export M_LOG=$OUT/$name.log; : > "$M_LOG"
  for step in "$@"; do
    if [[ "$step" == :* ]]; then
      m key "${step#:}"; sleep 0.8; n=$((n + 1)); m shot "K6-$name-$n" > /dev/null
    else
      m type "$step"; sleep 0.4
    fi
  done
  unset M_LOG
  m shot "K6-$name" > /dev/null
  "$H/savedoc" "K6 $name" "$OUT/$name.wn" > /dev/null || echo "$name: not saved"
  echo "$name done"
}
mkdir -p "$OUT"
variant shift one :shift+Return two :shift+Tab threee :shift+BackSpace ' four'
variant option one :super+Return two :super+Tab three :KP_Enter four
variant command one :alt+Return two :alt+KP_Enter three
"$H/wn" stop > /dev/null
