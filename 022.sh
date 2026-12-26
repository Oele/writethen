export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
powershell -ExecutionPolicy Bypass -File 'C:\look\switch.ps1'
for n in 1 2 3 4 5 6; do sleep 8; query session | grep -v -i listen; done
tasklist /v 2>/dev/null | grep -i -E 'logonui|explorer|winlogon' | cut -c1-150

exit 0
