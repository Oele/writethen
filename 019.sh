export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
cmd /c 'start /machine arm64 /min /wait powershell -ExecutionPolicy Bypass -File C:\look\truus.ps1'
sed -n '18,90p' /c/look/truus.txt
reg query 'HKCU\Control Panel\Desktop' /v PreferredUILanguages; reg query 'HKCU\Control Panel\Desktop' /v PreferredUILanguagesPending
cmd /c 'start mstsc /v:127.0.0.2 /w:1366 /h:768'
sleep 25
hand <<'H'
wins
shot a
H
query session; query user

exit 0
