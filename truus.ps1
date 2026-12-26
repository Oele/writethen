# Another user, who signs in for the first time at the screen itself, in place of the first.
$ErrorActionPreference = 'Continue'
Start-Transcript C:\look\truus.txt
Set-WinUILanguageOverride nl-NL
Copy-UserInternationalSettingsToSystem -WelcomeScreen $true -NewUser $true
$pw = (-join ((48..57)+(65..90)+(97..122) | Get-Random -Count 20 | ForEach-Object {[char]$_})) + 'aA1!'
New-LocalUser truus -Password (ConvertTo-SecureString $pw -AsPlainText -Force) -FullName 'Truus de Vries' -PasswordNeverExpires | Out-Null
Add-LocalGroupMember -SID S-1-5-32-545 -Member truus
$w = 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Winlogon'
Set-ItemProperty $w AutoAdminLogon '1'; Set-ItemProperty $w ForceAutoLogon '1'
Set-ItemProperty $w DefaultUserName truus; Set-ItemProperty $w DefaultDomainName $env:COMPUTERNAME; Set-ItemProperty $w DefaultPassword $pw
Remove-ItemProperty $w AutoLogonCount -ErrorAction Ignore
Remove-Item "$w\AutoLogonChecked" -ErrorAction Ignore
New-Item 'HKLM:\SOFTWARE\Policies\Microsoft\Windows\OOBE' -Force | New-ItemProperty -Name DisablePrivacyExperience -Value 1 -PropertyType DWord -Force | Out-Null
New-Item 'HKLM:\SOFTWARE\Policies\Microsoft\Edge' -Force | New-ItemProperty -Name HideFirstRunExperience -Value 1 -PropertyType DWord -Force | Out-Null
Stop-Transcript
tsdiscon
