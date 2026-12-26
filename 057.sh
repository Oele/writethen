export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Get-Process SystemPropertiesPerformance -ErrorAction Ignore | Stop-Process -Force'
t <<'H'
key win
wait 2
type WriteThen
wait 2
key enter
wait 4
type Dit mag weg.
wait 0.3
where
wins
press front :: Sluiten
wait 1
shot d1
press front :: Niet opslaan
wait 2
wins
key win
wait 2
type WriteThen
wait 2
key enter
wait 4
shot d2
wins
type Dit is een lange brief die ik niet heb bewaard, met Zoë erin.
key ctrl+n
wait 2
type En een tweede, ook niet bewaard.
wait 1
H
find /c/Users/truus/AppData/Local/WriteThen /c/Users/truus/AppData/Roaming/WriteThen -newermt '-3 minutes' -type f 2>/dev/null | grep -v -i webview2 | head; ls -la /c/Users/truus/AppData/Local/WriteThen

exit 0
