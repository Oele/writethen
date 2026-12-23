#!/bin/bash
# MG1: File ▸ Merge… to a new document: what a data document may look like and what the commands in
# a form letter do. The letter and the data document "data" are documents WriteThen wrote
# (see MG-common). Each variant once after a fresh boot: the letter is opened, Merge… ▸ New
# Document chosen, and what comes photographed (MG1-<v>) and, if no alert is up, saved
# (docs/MG1/<v>.wn). What an alert says is in the photograph; the next (MG1-<v>-2) shows what is
# there after Return.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG1
. "$HERE/experiments/MG-common"
CITIES='Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\nCarla\tOslo\t52'
LINE='«DATA data»[«Name»|«City»|«Age»]'

# --- The data document
variant plain "$LINE" "$CITIES"
variant commas "$LINE" 'Name,City,Age\nAnn,Paris,30\nBob,Rome,41'
variant textfile "$LINE" 'txt:Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\n'
variant mixed "$LINE" 'Name\tCity\tAge\nAnn,Paris,30\nBob\tRome,41'
variant commahead "$LINE" 'Name,City,Age\nAnn\tParis\t30\nBob,Rome\t41'
variant quotes "$LINE" 'Name,City,Age\n"Ann","Paris, France",30\n"Bob ""Bo"" B",Rome,"41"'
variant quotetab "$LINE" 'Name\tCity\tAge\n"Ann"\tParis, France\t30\nBob\t"Ro\tme"\t41\nCy\tthe "Old" one\t9'
variant curly "$LINE" 'Name,City,Age\n“Ann”,“Paris, France”,30\nBob,Rome,41'
variant quotedreturn "$LINE" 'Name,City,Age\nAnn,"Paris\nFrance",30\nBob,Rome,41'
variant empties "$LINE" 'Name\tCity\tAge\nAnn\t\t30\n\tRome\t\nCarla\nDora\tOslo\nEve\tBonn\t7\textra'
variant blanklines "$LINE" 'Name\tCity\tAge\nAnn\tParis\t30\n\nBob\tRome\t41\n\n'
variant lastreturn "$LINE" 'Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\n\t\t\n'
variant spaces "$LINE" 'Name, City ,Age\n Ann , Paris,30 \nBob,Rome,41'
variant onlynames "$LINE" 'Name\tCity\tAge'
variant nodata "$LINE" ' '
variant case '«DATA data»[«name»|«CITY»|«Age »|« Name»]' "$CITIES"
variant odd '«DATA data»[«First Name»|«2nd»|«A-b»|«Tel.»|«a_b»]' 'First Name\t2nd\tA-b\tTel.\ta_b\nAnn\ttwo\tdash\tdot\tlow\n'
variant twice '«DATA data»[«Name»|«City»]' 'Name\tName\tCity\nAnn\tBeth\tParis'
DATA_OPTIONS=--marks variant formatted "$LINE" 'Name\tCity\tAge\n<bold|Ann>\t<18|Paris>\tth<italic|ir>ty'
variant commandname '«DATA data»[«Next»|«Data»|«If»]' 'Next\tData\tIf\none\ttwo\tthree'

# --- The letter
variant nocommand 'Dear «Name».' "$CITIES"
variant nofile '«DATA nothing»Dear «Name».' "$CITIES"
variant later 'Dear friend,\n«DATA data»«Name» here.' "$CITIES"
variant laterfield 'Dear «Name»,\n«DATA data»«Name» here.' "$CITIES"
variant spaced '«  DATA   data  »[« Name »]' "$CITIES"
variant lower '«data data»[«Name»]' "$CITIES"
variant ownline '«DATA data»\nDear «Name»,\nBye' "$CITIES"
variant unknown '«DATA data»[«Name»|«Street»]' "$CITIES"
variant open '«DATA data»[«Name»|«City' "$CITIES"
variant stray '«DATA data»[«Name» 3 » 2]' "$CITIES"
variant nested '«DATA data»[«Na«City»me»]' "$CITIES"
variant empty '«DATA data»[«»|« »|«Name»]' "$CITIES"
variant emptyline '«DATA data»One\n«City»\nTwo\n«City» «Age»\nThree\n«Name»«City»\nFour' 'Name\tCity\tAge\nAnn\t\t\nBob\tRome\t41'
EXTRA='Name\tCity\nZoe\tKyiv\nYan\tLima' variant twodata '«DATA data»[«Name»]«DATA extra»[«Name»|«City»]' "$CITIES"
"$H/wn" stop > /dev/null
