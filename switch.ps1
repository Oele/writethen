# The other user at the screen itself, in place of the first.
$ErrorActionPreference = 'Continue'
$pw = (-join ((48..57)+(65..90)+(97..122) | Get-Random -Count 20 | ForEach-Object {[char]$_})) + 'aA1!'
Set-LocalUser truus -Password (ConvertTo-SecureString $pw -AsPlainText -Force)
$w = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
Set-ItemProperty $w AutoAdminLogon '1'; Set-ItemProperty $w ForceAutoLogon '1'
Set-ItemProperty $w DefaultUserName truus; Set-ItemProperty $w DefaultDomainName $env:COMPUTERNAME; Set-ItemProperty $w DefaultPassword $pw
Remove-ItemProperty $w AutoLogonCount -ErrorAction Ignore
Remove-Item "$w\AutoLogonChecked" -ErrorAction Ignore
Set-ItemProperty 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' DisablePrivacyExperience 1 -ErrorAction Ignore
New-Item 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' -Force | New-ItemProperty -Name DisablePrivacyExperience -Value 1 -PropertyType DWord -Force | Out-Null
tsdiscon
