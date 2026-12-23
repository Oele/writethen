#!/bin/bash
# F6: does WriteNow open the files WriteThen writes? Each variant takes a document an earlier
# experiment saved, reads it with WriteThen and writes it anew (core/examples/wnrewrite), puts
# the result on the Mac's shared volume ("Unix") with WriteNow's file type, opens it with
# File > Open in a freshly started WriteNow (harness/opendoc), takes a screenshot (F6-<variant>)
# and saves it as WriteNow to $WRITETHEN_LAB/docs/F6/<variant>.wn, so that WriteThen can compare
# what WriteNow saved with the document it started from. A variant that does not open leaves
# no file. Give variant names as arguments to run only those.
#
# Rewritten documents (the source in brackets): plain (F1 plain), twofonts, red, super, size24
# (F1), align3, tabdecimal300, fixed (F2), header, footnote, pagenum, highchars, softhyphen,
# twopara, footer, twonotes (F3).
# The same as plain, with one part of what WriteThen writes as a new document has it set to
# zeros instead: zerotail (the root after its slots, except the end of the chain),
# zeroprint (the print record), zeroheights (the heights in the index blocks), zerostyles (the
# six bytes after a paragraph style's character fields), zerotailsel (as zerotail, but the
# selection kept).
# And plain with the window's scroll position and size as WriteNow's own documents have them
# (scroll: 85, 596 and 612 at 0x10a, 0x10e and 0x110 of the root's content).
# To find what in the root's tail WriteNow needs (zerotail gave "error -21"), plain with one
# part of the tail set to zeros: ztmisc (0xbc-0x10f), ztpage (0x11e-0x16d), ztflag (0x18a),
# ztend (0x1b4-0x1c9 and 0x1d6-0x1d9). ztpage failed too; its parts: zthf (0x11e-0x121, the
# header's and footer's heights), ztmargins (0x12c-0x12f), ztstart (0x130-0x135), ztpaper
# (0x136-0x141), ztreduce (0x142-0x143), ztcolumns (0x144-0x16d). ztend failed as well; the
# fields in it that WriteThen does not leave at zero, one at a time: zt1b6, zt1c2, zt1d6 (which
# zeroed two bytes that were zero already) and zt1d8. Then the single fields of the parts that
# failed: zt12c, zt12e, zt136, zt138, zt13a, zt13c, zt13e, zt140, zt168, zt16a.
set -euo pipefail
HERE=$(cd "$(dirname "$0")/.." && pwd)
H=$HERE/harness
LAB=${WRITETHEN_LAB:?}
PY=${WRITETHEN_PYTHON:-python3}
OUT=$LAB/docs/F6
SHARED=$LAB/shared/F6
m() { "$H/m" "$@"; }

ONLY=" $* "
want() { [ "$ONLY" = "  " ] || [[ "$ONLY" == *" $1 "* ]]; }

mkdir -p "$OUT" "$SHARED/.finf"
(cd "$HERE/core" && cargo build -q --release --example wnrewrite)
REWRITE=$HERE/target/release/examples/wnrewrite
declare -A SOURCE=(
  [plain]=F1/plain [twofonts]=F1/twofonts [red]=F1/red [super]=F1/super [size24]=F1/size24
  [align3]=F2/align3 [tabdecimal300]=F2/tabdecimal300 [fixed]=F2/fixed
  [header]=F3/header [footnote]=F3/footnote [pagenum]=F3/pagenum [highchars]=F3/highchars
  [softhyphen]=F3/softhyphen [twopara]=F3/twopara [footer]=F3/footer [twonotes]=F3/twonotes
)
ORDER="plain twofonts red super size24 align3 tabdecimal300 fixed header footnote pagenum highchars softhyphen twopara footer twonotes zerotail zeroprint zeroheights zerostyles zerotailsel scroll ztmisc ztpage ztflag ztend zthf ztmargins ztstart ztpaper ztreduce ztcolumns zt1b6 zt1c2 zt1d6 zt1d8 zt12c zt12e zt136 zt138 zt13a zt13c zt13e zt140 zt168 zt16a"
for name in "${!SOURCE[@]}"; do
  "$REWRITE" "$LAB/docs/${SOURCE[$name]}.wn" "$SHARED/$name"
done
# The variants with zeros, made from WriteThen's plain.
"$PY" - "$SHARED" <<'PYEOF'
import os, struct, sys
out = sys.argv[1]
data = open(os.path.join(out, 'plain'), 'rb').read()

def blocks(d):
    at = 0x30
    while at + 16 <= len(d):
        n = struct.unpack('>I', d[at:at + 4])[0]
        if n < 16:
            break
        yield at, n, struct.unpack('>H', d[at + 12:at + 14])[0]
        at += n

root = struct.unpack('>I', data[0x14:0x18])[0]
d = bytearray(data)
tail = root + 16 + 0x8c
end = d[root + 16 + 0x1ca:root + 16 + 0x1d6]
d[tail:root + 16 + 474] = b'\0' * (474 - 0x8c)
d[root + 16 + 0x1ca:root + 16 + 0x1d6] = end
open(os.path.join(out, 'zerotail'), 'wb').write(d)
d[root + 16 + 0x18a:root + 16 + 0x1b8] = data[root + 16 + 0x18a:root + 16 + 0x1b8]
open(os.path.join(out, 'zerotailsel'), 'wb').write(d)
d = bytearray(data)
for at, v in ((0x10a, 85), (0x10e, 596), (0x110, 612)):
    d[root + 16 + at:root + 16 + at + 2] = struct.pack('>H', v)
open(os.path.join(out, 'scroll'), 'wb').write(d)
for name, spans in (('ztmisc', [(0xbc, 0x110)]), ('ztpage', [(0x11e, 0x16e)]), ('ztflag', [(0x18a, 0x18c)]),
                    ('ztend', [(0x1b4, 0x1ca), (0x1d6, 0x1da)]), ('zthf', [(0x11e, 0x122)]),
                    ('ztmargins', [(0x12c, 0x130)]), ('ztstart', [(0x130, 0x136)]), ('ztpaper', [(0x136, 0x142)]),
                    ('ztreduce', [(0x142, 0x144)]), ('ztcolumns', [(0x144, 0x16e)]),
                    ('zt1b6', [(0x1b6, 0x1b8)]), ('zt1c2', [(0x1c2, 0x1c4)]), ('zt1d6', [(0x1d6, 0x1d8)]),
                    ('zt1d8', [(0x1d8, 0x1da)])) + tuple(('zt%x' % a, [(a, a + 2)]) for a in (
                        0x12c, 0x12e, 0x136, 0x138, 0x13a, 0x13c, 0x13e, 0x140, 0x168, 0x16a)):
    d = bytearray(data)
    for a, b in spans:
        d[root + 16 + a:root + 16 + b] = b'\0' * (b - a)
    open(os.path.join(out, name), 'wb').write(d)
d = bytearray(data)
for at, n, kind in blocks(d):
    if kind == 15:
        d[at + 16:at + n] = b'\0' * (n - 16)
open(os.path.join(out, 'zeroprint'), 'wb').write(d)
d = bytearray(data)
for at, n, kind in blocks(d):
    if kind == 1:
        for e in range(at + 16, at + n, 16):
            d[e + 12:e + 16] = b'\0' * 4
open(os.path.join(out, 'zeroheights'), 'wb').write(d)
d = bytearray(data)
for at, n, kind in blocks(d):
    if kind == 5:
        c = at + 16
        count = struct.unpack('>I', d[c:c + 4])[0]
        for i in range(count):
            e = c + 8 + 8 * i
            r = e + struct.unpack('>I', d[e + 4:e + 8])[0]
            if d[r] == 0x30:
                d[r + 0x2e:r + 0x34] = b'\0' * 6
open(os.path.join(out, 'zerostyles'), 'wb').write(d)
PYEOF
for name in $ORDER; do
  printf 'nX^2nX^n\x01\x00%22s' '' | tr ' ' '\0' > "$SHARED/.finf/$name"
done

for name in $ORDER; do
  want "$name" || continue
  # A fresh WriteNow for each document, never closed (see F4).
  "$H/wn" stop > /dev/null; "$H/wn" start > /dev/null; m close
  "$H/opendoc" "Unix:F6:$name" || true
  sleep 3
  m move 790 590; sleep 0.3; m shot "F6-$name" > /dev/null
  if "$H/savedoc" "F6 $name" "$OUT/$name.wn" > /dev/null 2>&1; then
    echo "$name opened"
  else
    echo "$name: no document (see shot F6-$name)"
    m key Return; sleep 1
  fi
done
"$H/wn" stop > /dev/null
