# Installs WriteThen as a user without an administrator's rights does, opens documents by their type, and
# removes it: test-setup.ps1 SETUP LETTER FOLDER, with a document that ends in .wn and a folder for pictures.
param([string]$Setup, [string]$Letter, [string]$Folder)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$Setup, $Letter, $Folder = $Setup, $Letter, $Folder | ForEach-Object { (Resolve-Path $_).Path }
$Own = "$env:LOCALAPPDATA\Programs\WriteThen"
$Types = 'HKCU:\Software\Classes'
$Icon = "$([Environment]::GetFolderPath('Desktop'))\WriteThen.lnk"

function Expect([string]$what, [scriptblock]$so) {
    foreach ($n in 1..300) {
        if (& $so) { Write-Output "ok    $what"; return }
        Start-Sleep -Milliseconds 200
    }
    Picture 'setup-wrong'
    throw "WRONG $what"
}
function Picture([string]$name) {
    $all = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $picture = New-Object System.Drawing.Bitmap $all.Width, $all.Height
    [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen(0, 0, 0, 0, $picture.Size)
    $picture.Save("$Folder\$name.png")
}
# With the rights that every user has.
function Start-Plain([string]$command) { runas /trustlevel:0x20000 $command | Out-Null }
function Windows { @(Get-Process WriteThen -ErrorAction Ignore | Where-Object MainWindowTitle) }
# Keys for WriteThen's window, which something else on the screen may have gone before.
Add-Type -Namespace Test -Name Front -MemberDefinition @'
[DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
[DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
[DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint how, UIntPtr more);
'@
function Press([string]$keys) {
    foreach ($n in 1..50) {
        $window = (Windows).MainWindowHandle
        if ([Test.Front]::GetForegroundWindow() -eq $window) { break }
        # Only who had the last key may do that; this one means nothing.
        [Test.Front]::keybd_event(0xE8, 0, 0, [UIntPtr]::Zero)
        [Test.Front]::keybd_event(0xE8, 0, 2, [UIntPtr]::Zero)
        [Test.Front]::SetForegroundWindow($window) | Out-Null
        Start-Sleep -Milliseconds 200
    }
    [System.Windows.Forms.SendKeys]::SendWait($keys)
}
# Whether the installer or the uninstaller has ended, and what its log says.
function Ended([string]$log, [string]$says) {
    (Test-Path $log) -and -not (Get-Process WriteThen-windows*, unins*, _iu* -ErrorAction Ignore) -and (Select-String -Quiet $says $log)
}

Start-Plain "`"$Setup`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\setup.log`""
Expect 'it is installed for this user' { (Test-Path "$Own\unins000.exe") -and -not (Get-Process WriteThen-windows* -ErrorAction Ignore) }
Get-ChildItem $Own | Format-Table Name, Length | Out-String | Write-Output
(Get-Item "$Own\WriteThen.exe").VersionInfo | Format-List ProductName, FileVersion, FileVersionRaw, LegalCopyright | Out-String | Write-Output
Expect 'the Start menu has it' { Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\WriteThen.lnk" }
Expect 'and the desktop' { Test-Path $Icon }
Remove-Item $Icon

Invoke-Item $Letter
$title = "$(Split-Path -Leaf $Letter) $([char]0x2013) WriteThen"
Expect 'a document opens with it' { (Windows).MainWindowTitle -eq $title }
Start-Process "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\WriteThen.lnk"
Expect 'one from the Start menu too, in the same program' { (Windows).MainWindowTitle -like 'Untitled*' -and (Windows).Count -eq 1 }
Picture 'setup-opened'

# With something that is not saved WriteThen asks, and as nobody answers here it stays as it is.
$before, $dot = (Windows).Id, [char]0x2022
Press 'Anna'
Expect 'something is not saved' { (Windows).MainWindowTitle -like "$dot Untitled*" }
Start-Plain "`"$Setup`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\setup-busy.log`""
Expect 'a newer one does not come then' { Ended "$Folder\setup-busy.log" 'WriteThen is still open' }
Picture 'setup-busy'
Press '{ESC}'
Start-Plain "`"$Own\unins000.exe`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\remove-busy.log`""
Expect 'nor does it go' { Ended "$Folder\remove-busy.log" 'WriteThen is still open' }
Press '{ESC}'
if ((Windows).Id -ne $before -or -not (Test-Path "$Own\WriteThen.exe")) { throw 'WRONG it was closed' }
Press '^z'
Expect 'the text is taken back' { (Windows).MainWindowTitle -like 'Untitled*' }

Start-Plain "`"$Setup`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\setup-again.log`""
Expect 'a newer one can take its place while it runs' { (Ended "$Folder\setup-again.log" 'Installation process succeeded') -and -not (Get-Process WriteThen* -ErrorAction Ignore) }
if (Test-Path $Icon) { throw 'WRONG the desktop has it again' }
Invoke-Item $Letter
Expect 'which opens documents too' { (Windows).MainWindowTitle -eq $title -and (Windows).Id -ne $before }

# It is still open.
Start-Plain "`"$Own\unins000.exe`" /VERYSILENT /SUPPRESSMSGBOXES"
Expect 'nothing of it is left' { -not (Test-Path $Own) }
$left = @(Get-ChildItem $Types | Where-Object PSChildName -Like 'WriteThen*')
$left += @('.wn', '.mw' | Where-Object { Test-Path "$Types\$_" })
if ($left) { throw "WRONG the types are left: $left" }
Write-Output 'all right'
