export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
cd $WORK && powershell -ExecutionPolicy Bypass -File hand.ps1; ls -la $WORK
cat > /c/look/lang.ps1 <<'P'
$ErrorActionPreference = 'Continue'
Start-Transcript C:\look\lang.txt
Get-Date
Install-Language nl-NL
Get-Date
Get-InstalledLanguage | ft
Stop-Transcript
P
ps 'Start-Process powershell -ArgumentList "-ExecutionPolicy Bypass -File C:\look\lang.ps1" -WindowStyle Hidden'
export HAND='C:\look\hand.exe'; cd $OUT
hand <<'H'
min CASCADIA_HOSTING_WINDOW_CLASS
min hosted-compute-agent
min wsl
wins
shot start
H

exit 0
