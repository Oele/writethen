export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
cmd /c 'start /machine arm64 /min powershell -ExecutionPolicy Bypass -File C:\look\lang.ps1'
sleep 60
sed -n '4,60p' /c/look/lang.txt

exit 0
