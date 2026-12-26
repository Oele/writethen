export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Get-Process WriteThen | Stop-Process -Force'
sleep 1
cp /d/src/target/release/writethen.exe /c/Users/Public/WT.exe; ls -la /c/Users/Public/WT.exe
t <<'H'
run C:\Users\Public\WT.exe
wait 7
wins
shot c1
key enter
wait 0.5
key ctrl+p
wait 4
shot c2
press front :: Afdrukken
wait 3
type Gemaakt een⏎
wait 3
key ctrl+p
wait 4
press front :: Afdrukken
wait 3
type Gemaakt twee⏎
wait 3
H
cp /c/Users/truus/Documents/Gemaakt*.pdf .; cat /c/Users/Public/print.log

exit 0
