export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
tail -2 /c/b/build.log; node --version; S=$(ls -d /c/look/steps* "$PWD" 2>/dev/null); echo $S
ps 'Get-Process WriteThen | Stop-Process -Force'
cp /c/b/src/target/release/writethen.exe /c/Users/Public/WT.exe
printf 'set WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222\r\nstart "" C:\\Users\\Public\\WT.exe\r\n' > /c/Users/Public/wt.cmd
t <<'H'
run cmd.exe /c C:\Users\Public\wt.cmd
wait 8
wins
shot b1
H
curl -s http://127.0.0.1:9222/json | head -c 600
find /c/look /d/a /c/a -name cdp.js 2>/dev/null | head

exit 0
