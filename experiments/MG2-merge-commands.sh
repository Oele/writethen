#!/bin/bash
# MG2: the commands of a form letter: IF, SET, ASK, INCLUDE, OMIT and NEXT. Set up as MG1; the
# variants are kept in docs/MG2 the same way.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
MG=MG2
. "$HERE/experiments/MG-common"
CITIES='Name\tCity\tAge\nAnn\tParis\t30\nBob\tRome\t41\nCarla\tOslo\t52'
NUMBERS='Name\tAge\tOther\nAnn\t9\t41\nBob\t41\t41\nCy\t041\t41.0\nDan\t100\t99\nEve\t-3\t-10\nFay\t41.0\t41\nGus\t40.5\t40\nHal\t+41\t41'

# --- IF
variant numbers '«DATA data»«Age»:«IF Age > 40»>«ENDIF»«IF Age < 40»<«ENDIF»«IF Age = 41»=«ENDIF»«IF Age >= 41»≥«ENDIF»«IF Age <= 41»≤«ENDIF»«IF Age <> 41»≠«ENDIF»' "$NUMBERS"
variant fields '«DATA data»«Age» «Other»:«IF Age > Other»>«ENDIF»«IF Age < Other»<«ENDIF»«IF Age = Other»=«ENDIF»' "$NUMBERS"
variant texts '«DATA data»«Name»:«IF Name = "Ann"»q«ENDIF»«IF Name = Ann»w«ENDIF»«IF Name = "ann"»c«ENDIF»«IF Name = “Ann”»C«ENDIF»«IF Name > "Bob"»>«ENDIF»«IF Name < "Bob"»<«ENDIF»' "$CITIES"
variant tight '«DATA data»«Name»:«IF Name="Ann"»a«ENDIF»«IF Age>40»b«ENDIF»«IF Age≥41»c«ENDIF»«IF Age≤41»d«ENDIF»«IF Age≠41»e«ENDIF»' "$CITIES"
variant alone '«DATA data»«Name»:«IF City»yes«ELSE»no«ENDIF»' 'Name\tCity\nAnn\tParis\nBob\t\nCy\t \nDan\t0\nEve\tno'
variant blank '«DATA data»«Name»:«IF City = ""»empty«ELSE»full«ENDIF»' 'Name\tCity\nAnn\tParis\nBob\t\nCy\t '
variant notequal '«DATA data»«Name»:«IF City <> ""»full«ELSE»empty«ENDIF»' 'Name\tCity\nAnn\tParis\nBob\t'
variant ifnested '«DATA data»«Name»:«IF Age > 35»«IF City = "Rome"»roman«ELSE»other«ENDIF»«ELSE»young«ENDIF»' "$CITIES"
variant ifparas '«DATA data»One\n«IF City = "Rome"»\nRoman\n«ENDIF»\nTwo\n«IF City = "Rome"»Ciao\n«ENDIF»Three' "$CITIES"
variant ifand '«DATA data»«Name»:«IF Age > 35 AND City = "Rome"»both«ENDIF»' "$CITIES"
variant ifor '«DATA data»«Name»:«IF Age > 45 OR City = "Paris"»either«ENDIF»' "$CITIES"
variant ifnot '«DATA data»«Name»:«IF NOT City = "Rome"»not«ENDIF»' "$CITIES"
variant ifunknown '«DATA data»«Name»:«IF Street = "x"»x«ELSE»no«ENDIF»' "$CITIES"
variant ifopen '«DATA data»«Name»:«IF Age > 40»old' "$CITIES"
variant endifalone '«DATA data»«Name»:«ENDIF»x' "$CITIES"
variant elsealone '«DATA data»«Name»:«ELSE»x' "$CITIES"
variant ifbad '«DATA data»«Name»:«IF Age >»x«ENDIF»' "$CITIES"
variant lowercase '«DATA data»«Name»:«if Age > 40»old«else»young«endif»' "$CITIES"
variant wideends '«DATA data»«Name»:« IF  Age  >  40 »old« ELSE »young« ENDIF »' "$CITIES"
variant guillemets '«DATA data»«Name»:«IF «Age» > 40»old«ENDIF»' "$CITIES"
variant spacedname '«DATA data»«First Name»:«IF First Name = "Ann"»a«ENDIF»' 'First Name\tCity\nAnn\tParis\nBob\tRome'
variant odds '«DATA data»«Age»:«IF Age > 40»>«ENDIF»«IF Age = 41»=«ENDIF»' 'Name\tAge\nAnn\t"1,000"\nBob\t$50\nCy\t\nDan\tten\nEve\t41 years\nFay\t4e2\nGus\t50%'
variant twofields '«DATA data»«IF Age = Other»same«ELSE»not«ENDIF» «IF «Age» > «Other»»more«ENDIF»' "$NUMBERS"
variant order '«DATA data»«Name»:«IF 40 < Age»a«ENDIF»«IF "Ann" = Name»b«ENDIF»«IF Name="Ann Lee"»c«ENDIF»' "$CITIES"

# --- SET and ASK
variant set '«DATA data»«SET Word = "Hello"»«Word» «Name»' "$CITIES"
variant setbare '«DATA data»«SET Word = Hello there»[«Word»] «Name»' "$CITIES"
variant setfield '«DATA data»«SET Word = City»[«Word»] «Name»' "$CITIES"
variant setover '«DATA data»«Name» «SET Name = "Zed"»«Name»' "$CITIES"
variant setlater '«DATA data»[«Word»]«SET Word = Name»[«Word»]' "$CITIES"
variant setsum '«DATA data»«SET Word = Age + 1»[«Word»] «Age + 1»' "$CITIES"
variant setkeep '«DATA data»«Name»:«IF City = "Paris"»«SET Word = "was in Paris"»«ENDIF»[«Word»]' "$CITIES"
variant setquery '«DATA data»«SET Word =?»[«Word»] «Name»' "$CITIES" merge 'm shot MG2-setquery-a > /dev/null' 'm type "Hi all"; m key Return; sleep 3'
variant settext '«DATA data»«SET Word =?Which word»[«Word»] «Name»' "$CITIES" merge 'm shot MG2-settext-a > /dev/null' 'm type Hi; m key Return; sleep 3'
variant ask '«DATA data»«ASK Word =?Which word»[«Word»] «Name»' "$CITIES" merge 'm shot MG2-ask-a > /dev/null' 'm type One; m key Return; sleep 3' \
  'm shot MG2-ask-b > /dev/null' 'm type Two; m key Return; sleep 3' 'm shot MG2-ask-c > /dev/null' 'm type Three; m key Return; sleep 3'
variant askcancel '«DATA data»«ASK Word =?Which word»[«Word»] «Name»' "$CITIES" merge 'm type One; m key Return; sleep 3' 'm key alt+period; sleep 3'
variant askname '«DATA data»«ASK Word =?Word for «Name»»[«Word»] «Name»' "$CITIES" merge 'm shot MG2-askname-a > /dev/null' 'm type One; m key Return; sleep 3'
variant askvalue '«DATA data»«ASK Word = "x"»[«Word»] «Name»' "$CITIES"

# --- INCLUDE
EXTRA='Included one' variant include '«DATA data»A«INCLUDE extra»B «Name»' "$CITIES"
EXTRA='Included one\nand two' variant includelines '«DATA data»A«INCLUDE extra»B «Name»' "$CITIES"
EXTRA='<bold|Included> one of «Name»\nTimes 18 right|and two' EXTRA_OPTIONS=--marks variant includefields '«DATA data»A\n«INCLUDE extra»\nB «City»' "$CITIES"
EXTRA='txt:Included one\nand two' variant includetext '«DATA data»A«INCLUDE extra»B «Name»' "$CITIES"
variant includenone '«DATA data»A«INCLUDE nothing»B «Name»' "$CITIES"
EXTRA='Included one' variant includequoted '«DATA data»A«INCLUDE "extra"»B «Name»' "$CITIES"
EXTRA='Included one' variant includename '«DATA data»A«INCLUDE File»B «Name»' 'Name\tFile\nAnn\textra\nBob\textra'
# The document to include comes from WriteNow: opened from the disk and saved over itself.
EXTRA='Included one' variant includesaved '«DATA data»A«INCLUDE extra»B «Name»' "$CITIES" \
  'm key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; sleep 3' \
  'm type New; sleep 0.5; m key alt+s; sleep 2; m key Return; sleep 3; m key alt+w; sleep 2' merge
EXTRA='Included one' variant includetwice '«DATA data»A«INCLUDE extra»B«INCLUDE extra»C' 'Name\nAnn'

# --- OMIT and NEXT
variant omit '«DATA data»«IF City = "Rome"»«OMIT»«ENDIF»Dear «Name»' "$CITIES"
variant omitlate '«DATA data»Dear «Name»\n«IF City = "Rome"»«OMIT»«ENDIF»Bye' "$CITIES"
variant omitlast '«DATA data»«IF City = "Oslo"»«OMIT»«ENDIF»Dear «Name»' "$CITIES"
variant omitall '«DATA data»«OMIT»Dear «Name»' "$CITIES"
variant next '«DATA data»«Name»\n«NEXT»«Name»\nEnd' 'Name\nAnn\nBob\nCy\nDan'
variant nextend '«DATA data»«Name»\n«NEXT»«Name»\nEnd «IF Name = ""»none«ENDIF»' 'Name\nAnn\nBob\nCy'
variant nextif '«DATA data»«Name» «IF City = "Rome"»«NEXT»then «Name»«ENDIF»' "$CITIES"
variant nextlines '«DATA data»«Name»\n«NEXT»\n«Name»\n«NEXT»\n«Name»' 'Name\nAnn\nBob\nCy\nDan'
# Where a tag ends when a quoted value holds its end mark, or its quotation mark is not closed.
variant quotedend '«DATA data»«SET Word = "a » b"»[«Word»]«IF City = "Ro»me"»x«ENDIF»' "$CITIES"
variant openquote '«DATA data»«SET Word = "One»[«Word»] «Name»\nBye «Name»' "$CITIES"
variant quotename '«DATA data»[«"Name"»] [«IF "City" = Rome»x«ENDIF»] [«INCLUDE "extra"»]' "$CITIES"
variant onlyomit '«DATA data»Dear «Name»\nBye«OMIT»' "$CITIES"
variant askstop '«DATA data»Dear «Name», «ASK Word =?Which word»[«Word»] «City»\nBye' "$CITIES" merge 'm type One; m key Return; sleep 3' \
  'm shot MG2-askstop-a > /dev/null; m click 411 283; sleep 3'
# The documents WriteThen wrote were taken only once in a merge (include, includetwice). Text files,
# documents WriteNow saved, and documents that include themselves:
EXTRA='txt:Included one' variant includetexttwice '«DATA data»A«INCLUDE extra»B«INCLUDE extra»C «Name»' "$CITIES"
EXTRA='txt:one of «Name»«IF Age > 40» «INCLUDE extra»«ENDIF»' variant includeself '«DATA data»A«INCLUDE extra»B' 'Name\tAge\nAnn\t30\nBob\t41\nCy\t30'
EXTRA='one of «Name»«IF Age > 40» «INCLUDE extra»«ENDIF»' variant includeselfsaved '«DATA data»A«INCLUDE extra»B' 'Name\tAge\nAnn\t30\nBob\t41\nCy\t30' \
  'm key alt+o; look wait-dark 236 170 237 300 100 15; sleep 1; m type extra; sleep 0.8; m key Return; sleep 3' \
  'm type New; sleep 0.5; m key alt+s; sleep 2; m key Return; sleep 3; m key alt+w; sleep 2' merge
# A document WriteNow saved in an earlier experiment, not opened before.
EXTRA=lab:docs/MG1/plain.wn variant includekept '«DATA data»A«INCLUDE extra»B «Name»' "$CITIES"
EXTRA=lab:docs/MG1/plain.wn variant includekepttwice '«DATA data»A«INCLUDE extra»B«INCLUDE extra»C «Name»' "$CITIES"
# Fields within a command: askname showed one in a question.
variant setnested '«DATA data»«SET Word = «Name»»[«Word»]' "$CITIES"
variant setmixed '«DATA data»«SET Word = Dear «Name» of «City»»[«Word»] «SET Word = "Dear «Name»"»[«Word»]' "$CITIES"
variant iffield '«DATA data»«Name»:«IF Age > «Other»»more«ENDIF» «IF City = "«Name»"»same«ENDIF»' 'Name\tCity\tAge\tOther\nAnn\tAnn\t30\t40\nBob\tRome\t41\t40'
EXTRA='Included one' variant includenested '«DATA data»A«INCLUDE «File»»B' 'Name\tFile\nAnn\textra'
variant fieldnested '«DATA data»[««Which»»]' 'Name\tCity\tWhich\nAnn\tParis\tName\nBob\tRome\tCity'
variant asknested '«DATA data»«ASK Word =?For «Street» or «Name»? «IF Age > 40»Old«ENDIF»»[«Word»]' "$CITIES" merge 'm shot MG2-asknested-a > /dev/null' \
  'm key Return; sleep 2; m shot MG2-asknested-b > /dev/null' 'm type One; m key Return; sleep 3'
# Stop Merge in an error's alert, in the second letter; its place as the picture shows it.
STOP='m shot MG2-$name-a > /dev/null; m click 406 286; sleep 3'
variant stop '«DATA data»One «Name» «IF Name = Bob»«Street» «ENDIF»two «City»' "$CITIES" merge "$STOP"
variant stopfirst '«DATA data»One «Name» «Street» two «City»' "$CITIES" merge "$STOP"
variant omitnext '«DATA data»«Name» «IF Name = "Bob"»«OMIT»«ENDIF»«NEXT»«Name»' 'Name\nAnn\nBob\nCy\nDan\nEve'
variant lines '«DATA data»[«Name\nBye»] «City\n» end' "$CITIES"
variant setparas '«DATA data»«SET Word = "One\ntwo"»[«Word»]«IF Age > 40\n»old«ENDIF»' "$CITIES"
"$H/wn" stop > /dev/null
