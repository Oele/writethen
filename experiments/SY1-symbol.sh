#!/bin/bash
# SY1: what the characters of the Symbol font are. Opens a document of WriteThen's (the lab's
# sources/SY1/NAME) with every character of Mac OS Roman from ! on, at 18 points, in lines of 16 codes
# with a blank between two, and takes the pictures SY1-NAME, as it opens, and SY1-NAME-top.
#   symbol   in Symbol
#   plain    in Geneva, to compare
#   typed    quotation marks and an apostrophe typed in Symbol, with curly ones chosen as at first; then
#            the same characters made Geneva
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
[ $# -gt 0 ] || set -- symbol plain typed
for name in "$@"; do
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; "$H/m" close
  if [ "$name" = typed ]; then
    "$H/m" new; "$H/m" menu 252 9 264 140; sleep 1
    "$H/m" type "a \"b\" 'c' d's"; sleep 1; "$H/m" shot "SY1-typed" > /dev/null
    "$H/m" key alt+a; sleep 0.5; "$H/m" menu 252 9 264 60; sleep 1; "$H/m" shot "SY1-typed-geneva" > /dev/null
    echo "$name done"; continue
  fi
  mkdir -p "$LAB/shared/SY1/.finf"; cp "$LAB/sources/SY1/$name" "$LAB/shared/SY1/$name"
  { printf 'nX^2nX^n\001\000'; head -c 22 /dev/zero; } > "$LAB/shared/SY1/.finf/$name"
  "$H/opendoc" "Unix:SY1:$name"; sleep 2
  "$H/m" shot "SY1-$name" > /dev/null
  "$H/m" key Home; sleep 1; "$H/m" shot "SY1-$name-top" > /dev/null
  echo "$name done"
done
"$H/wn" stop > /dev/null
