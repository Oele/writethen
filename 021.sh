export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
cmd /c 'start mstsc /v:127.0.0.2 /w:1366 /h:768'
for n in 1 2 3 4 5 6 7 8; do sleep 6; hand "shot a$n"; query session | grep -v -i listen; done
hand wins

exit 0
