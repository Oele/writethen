export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
t <<'H'
key esc
wait 0.8
key ctrl+p
wait 2.5
shot c0
wins
press front :: Afdrukken
wait 3
type Uit Server⏎
wait 3
shot c1
wins
H
cp /c/Users/truus/Documents/*.pdf . ; ls /c/Users/truus/Documents
ps 'Get-PrintConfiguration "Microsoft Print to PDF" | Select PaperSize,PrintTicketXml | Format-List | Out-String -Width 300' | head -20

exit 0
