export HAND=C:\\look\\hand.exe
export MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL="*"; hand() { "$HAND" "$@"; }; ps() { powershell -NoProfile -ExecutionPolicy Bypass -Command "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $1"; }
# t: what the hands of the other user do.
t() { local n=/c/look/box/$RANDOM$RANDOM; { echo "out $(cygpath -w "$PWD")"; if [ $# -gt 0 ]; then echo "$*"; else cat; fi; } > $n.tmp; mv $n.tmp $n.do; local w=0; until [ -f $n.said ]; do sleep 0.25; w=$((w+1)); [ $w -lt ${T:-600} ] || { echo "NO ANSWER"; return 0; }; done; cat $n.said; unlink $n.said; }
ps 'Get-Content C:\Users\truus\Downloads\WriteThen-windows-x64-setup.exe -Stream Zone.Identifier; Get-ItemProperty HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer | fl SmartScreenEnabled; reg query HKLM\SOFTWARE\Policies\Microsoft\Windows\System; Get-ItemProperty HKLM:\SYSTEM\CurrentControlSet\Control\CI\Policy | fl VerifiedAndReputablePolicyState'
t <<'H'
press front :: Volgende*
wait 1
shot s2
press front :: Volgende*
wait 1
shot s3
press front :: Installeren
wait 4
shot s4
wins
H

exit 0
