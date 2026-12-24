#!/bin/bash
# RT2: what File ▸ Open… makes of an RTF file. Each variant is a file of its own on a second disk
# (harness/mkdisk), of type TEXT and creator MSWD, as WriteNow's own RTF files are. It is opened in
# a freshly started WriteNow, photographed (RT2-<v>) and saved as WriteNow (docs/RT2/<v>.wn), to
# be read with core/examples/wndump. The files written here by hand have one subject each:
#   look fonts sizes raise colours   how characters look
#   align indents margins tabs deftab spacing keep   paragraphs
#   styles breaks sections bands facing notes fields table pict page text ansi   the rest
#   cells borders merged left wide long rows nested ends   tables, more closely
#   lists smallcaps   bullets and numbers as text, small capitals among capitals
#   word libre cocoa   a file as Word, LibreOffice and TextEdit write them today (made up by hand)
#   bare            a file with nothing but text and \par
# X1/NAME, F1/NAME, F2/NAME, F3/NAME and E1/NAME are files WriteNow wrote in those experiments.
# Give variant names to run only those.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/RT2
SOURCES=$LAB/sources/RT2
m() { "$H/m" "$@"; }
mkdir -p "$OUT" "$SOURCES"
export WRITETHEN_SECOND_DISK=$LAB/run/disk.dsk
# Another run of this script may be reading a file while this one writes the same.
rtf() { cat > "$SOURCES/$1.$$"; mv "$SOURCES/$1.$$" "$SOURCES/$1"; MADE="$MADE $1"; }
MADE=
rtf bare <<'EOF'
{\rtf1 One\par Two\par}
EOF
rtf look <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 plain {\b bold} {\i italic} {\ul single} {\uldb double} {\uld dotted} {\ulw words only} {\ulth thick} {\uldash dashed}\par
{\outl outline} {\shad shadow} {\strike strike} {\striked1 two} {\expnd-4 condensed} {\expnd4 extended} {\expndtw-20 twips} {\expnd-1 little}\par
{\caps caps} {\scaps small} {\v hidden} {\b\i both\b0  italic\i0  none} {\b bold \plain\fs24 plain} {\embo embossed} {\impr engraved} {\lang1033 words} end\par}
EOF
rtf fonts <<'EOF'
{\rtf1\mac\deff1{\fonttbl{\f0\fnil Geneva;}{\f1\froman Times;}{\f2\froman\fcharset0 Times New Roman;}{\f3\fswiss Helvetica;}{\f4\fmodern Courier;}{\f5\ftech Symbol;}{\f6\fswiss Arial;}{\f7\fnil Nosuchfont;}{\f20\froman Palatino;}{\f21\froman\fcharset0\fprq2{\*\panose 02040503050406030204}Cambria{\*\falt Georgia};}}\pard\plain default \f0 geneva \f1 times \f2 timesnew \f3 helvetica \f4 courier \f5 abc \f6 arial \f7 nosuch \f20 palatino \f21 cambria \f9 undefined\par}
EOF
rtf sizes <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain default \fs18 nine \fs25 half \fs28 fourteen \fs48 twentyfour \fs2 one \fs300 big \fs0 zero \fs24 end\par}
EOF
rtf raise <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 a{\up8 four} b{\up6 three} c{\dn8 four} d{\up5 odd} e{\super sup} f{\sub sub} g{\up20 ten} h{\up8 up\up0 down} i{\super sup\nosupersub  none} end\par}
EOF
rtf colours <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}{\colortbl;\red255\green0\blue0;\red18\green86\blue154;\red255\green255\blue0;\red255\green255\blue255;}\pard\plain\fs24 auto {\cf1 red} {\cf2 steel} {\cf0 none} {\cf9 unknown} {\cb3 back} {\highlight3 marked} {\cf4 white} end\par}
EOF
rtf align <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 left\par\qc centre\par\qr right\par\qj both\par\ql left again\par\qr right\par\pard after\par}
EOF
rtf indents <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 none\par\pard\li720 left\par\pard\fi360 first\par\pard\li720\fi-360\ri1440 hanging\par\pard\li-360 outside\par\pard\ri-720 beyond\par\pard\li100\fi33 odd\par}
EOF
rtf margins <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\margl2160\margr720\margt1080\margb2880\pard\plain\fs24 none\par\pard\li720\ri360\tx1440 left\par\qr right\par}
EOF
rtf tabs <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 none\tab b\par\pard\tx1000\tqc\tx2880\tqr\tx4320\tqdec\tx5760 a\tab b\tab c\tab d\tab 1.5\par\pard\tldot\tx1440\tlhyph\tqr\tx2880\tlul\tx4320\tlth\tx5760\tleq\tx7200 a\tab b\tab c\tab d\tab e\tab f\par\pard\tb2880\tx4320 a\tab b\par}
EOF
rtf deftab <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\deftab360\pard\plain\fs24 none\tab b\par\pard\tx2880 one\tab b\tab c\par}
EOF
rtf spacing <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 none\par\pard\sl240 at least\par\pard\sl-240 exactly\par\pard\sl480\slmult1 double\par\pard\sl360\slmult0 least\par\pard\sl0 zero\par\pard\sl1000 automatic?\par\pard\sb240 before\par\pard\sa240 after\par\pard\sb120\sa120\sl300 all\par\pard end\par}
EOF
rtf keep <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 none\par\pard\keep kept\par\pard\keepn with next\par\pard\keep\keepn both\par\pard\pagebb new page\par\pard end\par}
EOF
rtf styles <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}{\f1\froman Times;}}{\stylesheet{\f1\fs20\snext0 Normal;}{\s1\qc\b\f1\fs36\sbasedon0\snext0 heading 1;}{\s2\li720\f1\fs20\sbasedon0\snext2 Quote;}{\*\cs3\additive\i Emphasis;}{\s4\f1\fs20\sbasedon2\snext4 Body Style;}}\pard\plain\s1\qc\b\f1\fs36 Heading\par\pard\plain\f1\fs20 normal {\cs3\i stressed} text\par\pard\plain\s2\li720\f1\fs20 quoted\par\pard\plain\s2\li1440\f1\fs28 changed\par\pard\plain\s4\f1\fs20 body\par\pard\plain\s7 unknown\par}
EOF
rtf breaks <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 one\par\page two\par three\page four\par five\line six\par\column seven\par eight\column nine\par\page\page ten\par}
EOF
rtf sections <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\sectd\cols2\colsx360\pard\plain\fs24 one\par two\sect\sectd\sbknone\pard three\par\sect\sectd\sbkpage\pard four\par\sect\sectd\sbkcol five\par}
EOF
rtf bands <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}{\header\pard\plain\qc\fs24 Head {\chpgn}\par}{\footer\pard\plain\qr\fs24 Foot\par}\pard\plain\fs24 body\par}
EOF
rtf facing <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\facingp\titlepg{\headerl\pard\plain\fs24 Left head\par}{\headerr\pard\plain\fs24 Right head\par}{\headerf\pard\plain\fs24 First head\par}{\footerl\pard\plain\fs24 Left foot\par}{\footerr\pard\plain\fs24 Right foot\par}{\footerf\pard\plain\fs24 First foot\par}\pard\plain\fs24 body\par\page more\par}
EOF
rtf notes <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 one{\fs18\up6\chftn{\footnote\pard\plain\fs20{\fs18\up6\chftn} first\par}} two{\super\chftn}{\footnote\pard\plain\fs20{\super\chftn} second\par again} three{\footnote * own mark} four{\super\chftn}{\footnote\ftnalt\pard\plain\fs20{\super\chftn} endnote} end\par}
EOF
rtf fields <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 page \chpgn  date \chdate  time \chtime  end\par page {\field{\*\fldinst PAGE}{\fldrslt 7}} date {\field{\*\fldinst DATE}{\fldrslt today}} link {\field{\*\fldinst HYPERLINK "http://example.com/"}{\fldrslt{\ul here}}} end\par}
EOF
rtf table <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 before\par\trowd\trgaph108\trleft-108\clbrdrt\brdrs\clbrdrl\brdrs\clbrdrb\brdrs\clbrdrr\brdrs\cellx2160\clbrdrt\brdrs\clbrdrl\brdrs\clbrdrb\brdrs\clbrdrr\brdrs\cellx5760\pard\intbl A1\cell B1\cell\row\trowd\trgaph108\trleft-108\cellx2160\cellx5760\pard\intbl A2\cell\b B2\b0\par b2\cell\row\pard after\par}
EOF
rtf pict <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 one {\pict\macpict\picw20\pich10
002500000000000a0014110101000a00000000000a00143100000000000a0014ff} two {\pict\wmetafile8\picw100\pich100\picwgoal400\pichgoal400 0100090000030b0000000000050000000000} three {\*\shppict{\pict\pngblip\picw1\pich1\picwgoal400\pichgoal400
89504e470d0a1a0a0000000d4948445200000001000000010802000000907753de0000000c49444154789c63f8cfc0000003010100c9fe92ef0000000049454e44ae426082}} four\par}
EOF
rtf page <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\paperw16838\paperh11906\landscape\margl1440\margr1440\margt1440\margb1440\cols2\pgnstart5\ftnstart3\pard\plain\fs24 landscape\par}
EOF
rtf text <<'EOF'
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 e\'8e u\'9f \lquote q\rquote  \ldblquote Q\rdblquote  \bullet  \endash  \emdash  a\~b a\-b a\_b \{\}\\ \emspace m \enspace n
 joined\
paragraph {\*\unknown gone} {\unknown stays} \unknownword words \u8364? \u233\'8e {\uc2\u8364 xy}. {\info{\title Title}}{\bkmkstart b}mark{\bkmkend b}{\xe entry} {\v{\tc title}} end\par}
EOF
rtf ansi <<'EOF'
{\rtf1\ansi\deff0{\fonttbl{\f0\fnil Geneva;}}\pard\plain\fs24 caf\'e9 na\'efve \'93quoted\'94 \'96 \'80 end\par}
EOF
HEAD='{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}{\colortbl;\red255\green0\blue0;\red255\green255\blue0;}\pard\plain\fs24 '
B='\clbrdrt\brdrs\clbrdrl\brdrs\clbrdrb\brdrs\clbrdrr\brdrs'
rtf cells <<EOF
${HEAD}before\par
\trowd\trgaph180$B\cellx2880$B\cellx5760\pard\intbl\li200\fi100\ri300\tx1000 indented\cell\pard\intbl\qc\sl-400 centred\cell\row
\trowd\trgaph0$B\cellx2880$B\cellx5760\pard\intbl none\cell\pard\intbl\s1\li80 own\tab b\cell\row
\pard after\par}
EOF
rtf borders <<EOF
${HEAD}before\par
\trowd\trgaph60\clbrdrt\brdrth\clbrdrr\brdrdb\clcbpat1\cellx1440\clbrdrt\brdrdot\clbrdrb\brdrs\brdrw40\clshdng2500\cellx2880\clbrdrl\brdrhair\clbrdrr\brdrs\brdrw15\clshdng10000\cellx4320\clbrdrb\brdrdash\clcfpat2\clshdng5000\cellx5760\pard\intbl a\cell b\cell c\cell d\cell\row
\trowd\trgaph60\trbrdrt\brdrs\trbrdrl\brdrs\trbrdrb\brdrs\trbrdrr\brdrs\trbrdrh\brdrs\trbrdrv\brdrs\cellx1440\cellx2880\cellx4320\cellx5760\pard\intbl e\cell f\cell g\cell h\cell\row
\pard after\par}
EOF
rtf merged <<EOF
${HEAD}before\par
\trowd\trgaph60\clmgf$B\cellx1440\clmrg$B\cellx2880$B\cellx4320\pard\intbl wide\cell\cell c1\cell\row
\trowd\trgaph60\clvmgf$B\cellx1440$B\cellx2880$B\cellx4320\pard\intbl tall\cell b2\cell c2\cell\row
\trowd\trgaph60\clvmrg$B\cellx1440$B\cellx2880$B\cellx4320\pard\intbl\cell b3\cell c3\cell\row
\trowd\trgaph60$B\cellx2160$B\cellx4320\pard\intbl a4\cell b4\cell\row
\pard after\par}
EOF
rtf left <<EOF
${HEAD}before\par
\trowd\trgaph60\trleft720$B\cellx2160$B\cellx3600\pard\intbl a\cell b\cell\row
\pard between\par
\trowd\trgaph60\trqc$B\cellx1440$B\cellx2880\pard\intbl c\cell d\cell\row
\pard\li720 after\par}
EOF
rtf wide <<EOF
${HEAD}before\par
\trowd\trgaph108\trleft-108$B\cellx4680$B\cellx9468\pard\intbl a\cell b\cell\row
\pard between\par
\trowd\trgaph108$B\cellx7200$B\cellx14400\pard\intbl c\cell d\cell\row
\pard after\par}
EOF
rtf long < <(printf '%s' "${HEAD}before\\par"; for n in $(seq 1 60); do printf '\n%s' "\\trowd\\trgaph60$B\\cellx1440$B\\cellx4320\\pard\\intbl a$n\\cell b$n\\cell\\row"; done; printf '\n\\pard after\\par}')
rtf rows <<EOF
${HEAD}before\par
\trowd\trgaph60\trrh800$B\cellx1440$B\cellx4320\pard\intbl at least\cell b\cell\row
\trowd\trgaph60\trrh-300$B\cellx1440$B\cellx4320\pard\intbl exactly\par two\cell b\cell\row
\trowd\trgaph60$B\cellx1440$B\cellx4320\pard\intbl one\cell\row
\trowd\trgaph60$B\cellx1440$B\cellx4320\pard\intbl a\cell b\cell c\cell\row
\pard after\par}
EOF
rtf nested <<EOF
${HEAD}before\par
\pard\intbl outer \par\pard\intbl\itap2 x\nestcell{\nonesttables\par}\pard\intbl\itap2 y\nestcell{\nonesttables\par}{\*\nesttableprops\trowd\cellx500\cellx1000\nestrow}{\nonesttables\par}\pard\intbl rest\cell second\cell\trowd\trgaph60$B\cellx2880$B\cellx5760\row
\pard after\par}
EOF
rtf ends <<EOF
{\rtf1\mac\deff0{\fonttbl{\f0\fnil Geneva;}}\trowd$B\cellx1440$B\cellx2880\pard\plain\fs24\intbl a\cell b\cell\row\pard\par\trowd$B\cellx1440$B\cellx2880\pard\intbl c\cell d\cell\row}
EOF
rtf lists <<EOF
${HEAD}list\par
\pard{\listtext\pard\plain\f0 \bullet\tab}\ls1\fi-360\li720 one\par
\pard{\pntext\pard\plain\f0 2.\tab}{\*\pn\pnlvlbody\pndec\pnstart2{\pntxta .}}\fi-360\li720 two\par}
EOF
rtf smallcaps <<EOF
${HEAD}{\scaps Small Caps 12} {\fs48\scaps Large} {\fs20\scaps ten} {\fs18\scaps nine} end\par}
EOF
rtf word <<'EOF'
{\rtf1\adeflang1025\ansi\ansicpg1252\uc1\adeff0\deff0\stshfdbch31505\stshfloch31506\stshfhich31506\stshfbi0\deflang1033\deflangfe1033{\fonttbl{\f0\fbidi \froman\fcharset0\fprq2{\*\panose 02020603050405020304}Times New Roman;}{\f37\fbidi \fswiss\fcharset0\fprq2{\*\panose 020f0502020204030204}Calibri;}{\flomajor\f31500\fbidi \froman\fcharset0\fprq2{\*\panose 02020603050405020304}Times New Roman;}{\f39\fbidi \froman\fcharset238\fprq2 Times New Roman CE;}}{\colortbl;\red0\green0\blue0;\red0\green0\blue255;\red192\green0\blue0;}{\*\defchp \f31506\fs22 }{\*\defpap \ql \li0\ri0\sa160\sl259\slmult1\widctlpar\wrapdefault\aspalpha\aspnum\faauto\adjustright\rin0\lin0\itap0 }\noqfpromote {\stylesheet{\ql \li0\ri0\sa160\sl259\slmult1\widctlpar\wrapdefault\faauto\adjustright\rin0\lin0\itap0 \rtlch\fcs1 \af0\afs22\alang1025 \ltrch\fcs0 \f37\fs22\lang1033\langfe1033\cgrid\langnp1033\langfenp1033 \snext0 \sqformat \spriority0 Normal;}{\*\cs10 \additive \ssemihidden \sunhideused \spriority1 Default Paragraph Font;}}{\*\rsidtbl \rsid1\rsid2}{\mmathPr\mmathFont34\mbrkBin0}{\info{\author Nobody}{\operator Nobody}{\creatim\yr2026\mo1\dy1}{\version1}}{\*\xmlnstbl {\xmlns1 http://schemas.microsoft.com/office/word/2003/wordml}}\paperw12240\paperh15840\margl1440\margr1440\margt1440\margb1440\gutter0\ltrsect
\widowctrl\ftnbj\aenddoc\trackmoves0 \fet0{\*\wgrffmtfilter 2450}\sectd \ltrsect\linex0\endnhere\sectlinegrid360\sectdefaultcl\sftnbj {\*\pnseclvl1\pnucrm\pnstart1\pnindent720\pnhang {\pntxta .}}\pard\plain \ltrpar\ql \li0\ri0\sa160\sl259\slmult1\widctlpar\wrapdefault\aspalpha\aspnum\faauto\adjustright\rin0\lin0\itap0 \rtlch\fcs1 \af0\afs22\alang1025 \ltrch\fcs0 \f37\fs22\lang1033\langfe1033\cgrid\langnp1033\langfenp1033 {\rtlch\fcs1 \af0 \ltrch\fcs0 \insrsid1 Hello }{\rtlch\fcs1 \ab\af0 \ltrch\fcs0 \b\insrsid1\charrsid2 bold}{\rtlch\fcs1 \af0 \ltrch\fcs0 \insrsid1  world.
\par It\rquote s \ldblquote quoted\rdblquote  text.}{\rtlch\fcs1 \af0 \ltrch\fcs0 \insrsid2
\par }{\*\themedata 504b030414}{\*\latentstyles\lsdstimax376{\lsdlockedexcept \lsdqformat1 Normal;}}{\*\datastore 01050000}}
EOF
rtf libre <<'EOF'
{\rtf1\ansi\deff3\adeflang1025
{\fonttbl{\f0\froman\fprq2\fcharset0 Times New Roman;}{\f1\froman\fprq2\fcharset2 Symbol;}{\f3\froman\fprq2\fcharset0 Liberation Serif{\*\falt Times New Roman};}}
{\colortbl;\red0\green0\blue0;\red0\green0\blue255;}
{\stylesheet{\s0\snext0\rtlch\af8\afs24\alang1081 \ltrch\lang1033\langfe2052\hich\af3\loch\widctlpar\hyphpar0\ltrpar\cf0\f3\fs24\lang1033\kerning1\dbch\af7\langfe2052 Normal;}
{\s16\sbasedon0\snext16\rtlch\ltrch\hich\loch\sl276\slmult1\sb0\sa140 Body Text;}
}{\*\generator LibreOffice/24.2 LibreOffice_project}{\info{\creatim\yr0\mo0\dy0}}{\*\userprops}\deftab709
\hyphauto1\viewscale100\formshade\paperh16838\paperw11906\margl1134\margr1134\margt1134\margb1134\sectd\sbknone\sftnnar\saftnnrlc\sectunlocked1\pgwsxn11906\pghsxn16838\marglsxn1134\margrsxn1134\margtsxn1134\margbsxn1134\ftnbj\ftnstart1\ftnrstcont\ftnnar\aenddoc\aftnrstcont\aftnstart1\aftnnrlc
\pard\plain \s16\rtlch\ltrch\hich\loch\sl276\slmult1\sb0\sa140{\rtlch\ltrch\loch
Hello }{\b\rtlch\ab \ltrch\loch
bold}{\rtlch\ltrch\loch
 world.}
\par \pard\plain \s16\rtlch\ltrch\hich\loch\sl276\slmult1\sb0\sa140{\rtlch\ltrch\loch
It\u8217\'92s fine.}
\par }
EOF
rtf cocoa <<'EOF'
{\rtf1\ansi\ansicpg1252\cocoartf2761
\cocoatextscaling0\cocoaplatform0{\fonttbl\f0\fswiss\fcharset0 Helvetica;\f1\fswiss\fcharset0 Helvetica-Bold;}
{\colortbl;\red255\green255\blue255;}
{\*\expandedcolortbl;;}
\paperw11900\paperh16840\margl1440\margr1440\vieww11520\viewh8400\viewkind0
\pard\tx720\tx1440\tx2160\pardirnatural\partightenfactor0

\f0\fs24 \cf0 Hello 
\f1\b bold
\f0\b0  world.\
It\'92s fine.}
EOF
ALL="$MADE X1/table X1/date X1/line X1/page X1/breaks X1/hyphen X1/quotes X1/notes X1/header F1/super F1/sub F1/undergray F1/condense F2/fixed F2/tabdecimal300 F2/left150 F2/first150 F2/right700 F3/highchars F3/keep F3/headerstyle F3/secondruler"
[ $# -gt 0 ] || set -- $ALL
for v in "$@"; do
  name=${v/\//-}
  case $v in
    */*) file=$LAB/docs/$v.rtf;;
    *) file=$SOURCES/$v;;
  esac
  [ -f "$file" ] || { echo "$v: no such file"; continue; }
  "$H/wn" stop > /dev/null
  "$PY" "$H/mkdisk" "$WRITETHEN_SECOND_DISK" "$file=source:TEXT:MSWD"
  "$H/wn" start > /dev/null; m close
  if "$H/opendoc" Work:source; then
    sleep 4; m move 790 590; sleep 0.5; m shot "RT2-$name" > /dev/null
    "$H/savedoc" "RT2 $name" "$OUT/$name.wn" > /dev/null 2>&1 || { m shot "RT2-$name-unsaved" > /dev/null; echo "$name: not saved"; }
  else
    m shot "RT2-$name" > /dev/null; echo "$name: does not open"
  fi
  echo "$name done"
done
"$H/wn" stop > /dev/null
