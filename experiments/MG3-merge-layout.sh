#!/bin/bash
# MG3: what the merged document looks like: formats of what is put in, rulers, headers, footers,
# notes, tables, page breaks and Page Setup of the letter; and which records come with a range.
# Set up as MG1; kept in docs/MG3. The variants r… fill in From and To in the Merge dialog.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG3
. "$HERE/experiments/MG-common"
CITIES='Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\nCarla\tOslo\t52'

# --- Formats
LETTER_OPTIONS=--marks variant formats '«DATA data»1 «<bold|N>ame» 2 <italic|«>Name» 3 «Na<bold|me>» 4 «Name<bold|»> 5 <18|«Name»> 6' "$CITIES"
LETTER_OPTIONS=--marks DATA_OPTIONS=--marks variant bothformats '«DATA data»1 «<bold|N>ame» 2 <18|«Name»> 3' 'Name\tCity\n<italic|Ann>\tParis\nB<outline|o>b\tRome'
LETTER_OPTIONS=--marks variant ifformats '«DATA data»<bold|«IF City = Oslo»>old«ELSE»<italic|young>«ENDIF» <18|«SET Word = Name»>«Word»' "$CITIES"
variant rulers 'Times 14 right|«DATA data»«Name»,\nHelvetica 10 center|«City»\nEnd' "$CITIES"
DATA_OPTIONS='--font Times --size 14' variant datafont '«DATA data»1 «Name» 2' "$CITIES"
LETTER_OPTIONS=--marks variant returnformat '«DATA data»1 <18|«City»> 2' 'Name,City\nAnn,"Paris\nFrance"'
variant rulerone 'Times 14 right|«DATA data»Dear «Name»' "$CITIES"
variant rulerlast '«DATA data»Dear «Name»\nTimes 14 right|End' "$CITIES"

# --- Parts of the document
LETTER_OPTIONS='--header Head_«Name»_# --footer Foot_«City»' variant bands '«DATA data»Dear «Name»' "$CITIES"
LETTER_OPTIONS='--odd-header Odd_«Name»_#' variant oddheader '«DATA data»Dear «Name»' "$CITIES"
variant notes '«DATA data»Dear «Name»^Note for «Name»\nBye^Second' "$CITIES"
LETTER_OPTIONS='--odd-header Odd_«Name»' variant partsnext '«DATA data»«Name»^«Name»\n«NEXT»«Name»^«Name»' 'Name\nAnn\nBob\nCy\nDan'
variant notedropped '«DATA data»One^First\n«IF Name = "Ann"»Two^Second\n«ENDIF»Three^Third\n«Name»' "$CITIES"
variant pages '«DATA data»Dear «Name»\n\fSecond page «City»' "$CITIES"
variant breakfirst '\f«DATA data»Dear «Name»\nBye' "$CITIES"
variant endempty '«DATA data»Dear «Name»\n\n' "$CITIES"
variant kept '«DATA data»~Dear «Name»\n~Kept «City»\nBye' "$CITIES"
LETTER_OPTIONS='--columns 2 --wrap 30 --fractional' variant setup '«DATA data»Dear «Name»' "$CITIES"
variant closing '«DATA data»Dear «Name»' "$CITIES" merge 'm key alt+w; sleep 2' 'm shot MG3-closing-a > /dev/null; m key alt+period; sleep 1'
variant onlydata '«DATA data»' "$CITIES"
LQ='m key super+backslash' RQ='m key super+shift+backslash'
variant table '«DATA data»Dear «Name»' "$CITIES" 'm click 560 300; sleep 1' 'm key alt+shift+t; sleep 1; m key Return; sleep 2' \
  "$LQ; m type Name; $RQ" 'm key Tab' "$LQ; m type City; $RQ" 'm key Tab; m type plain; sleep 1' merge
# Which record the cells take when a NEXT stands behind the table.
variant tablenext '«DATA data»«Name»\n«NEXT»«Name»' "$CITIES" 'm click 560 68; sleep 1' 'm key alt+shift+t; sleep 1; m key Return; sleep 2' \
  "$LQ; m type Name; $RQ" 'm key Tab' "$LQ; m type City; $RQ" 'm key Tab; m type plain; sleep 1' merge

# --- The range
range() { # range FROM TO: chosen by typing in the fields
  m menu 53 9 80 219; sleep 1.5
  if [ -n "$1" ]; then m click 412 203; sleep 0.3; m type "$1"; fi
  if [ -n "$2" ]; then m click 505 203; sleep 0.3; m type "$2"; fi
  sleep 0.5; m shot "MG3-$name-dialog" > /dev/null; m click 478 262; sleep 4
}
FIVE='Name\nAnn\nBob\nCarla\nDora\nEve'
variant rmiddle '«DATA data»«Name»' "$FIVE" 'range 2 4'
variant rfrom '«DATA data»«Name»' "$FIVE" 'range 3 ""'
variant rto '«DATA data»«Name»' "$FIVE" 'range "" 2'
variant rzero '«DATA data»«Name»' "$FIVE" 'range 0 2'
variant rbeyond '«DATA data»«Name»' "$FIVE" 'range 4 9'
variant rafter '«DATA data»«Name»' "$FIVE" 'range 7 9'
variant rturned '«DATA data»«Name»' "$FIVE" 'range 4 2'
variant rletters '«DATA data»«Name»' "$FIVE" 'range x 2'
variant romit '«DATA data»«IF Name = "Bob"»«OMIT»«ENDIF»«Name»' "$FIVE" 'range 1 3'
variant rnext '«DATA data»«Name» «NEXT»«Name»' "$FIVE" 'range 2 3'
"$H/wn" stop > /dev/null
