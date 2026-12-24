# Installs WriteThen as a user without an administrator's rights does, opens documents by their type, and
# removes it: test-setup.ps1 SETUP LETTER FOLDER, with a document that ends in .wn and a folder for pictures.
param([string]$Setup, [string]$Letter, [string]$Folder)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$Setup, $Letter = (Resolve-Path $Setup).Path, (Resolve-Path $Letter).Path
$Own = "$env:LOCALAPPDATA\Programs\WriteThen"
$Types = 'HKCU:\Software\Classes'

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

Start-Plain "`"$Setup`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\setup.log`""
Expect 'it is installed for this user' { (Test-Path "$Own\unins000.exe") -and -not (Get-Process WriteThen-windows* -ErrorAction Ignore) }
Get-ChildItem $Own | Format-Table Name, Length | Out-String | Write-Output
(Get-Item "$Own\WriteThen.exe").VersionInfo | Format-List ProductName, FileVersion, FileVersionRaw, LegalCopyright | Out-String | Write-Output
Expect 'the Start menu has it' { Test-Path "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\WriteThen.lnk" }

Invoke-Item $Letter
$title = "$(Split-Path -Leaf $Letter) $([char]0x2013) WriteThen"
Expect 'a document opens with it' { (Windows).MainWindowTitle -eq $title }
Start-Process "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\WriteThen.lnk"
Expect 'one from the Start menu too, in the same program' { (Windows).MainWindowTitle -like 'Untitled*' -and (Windows).Count -eq 1 }
Picture 'setup-opened'

$before = (Windows).Id
Start-Plain "`"$Setup`" /VERYSILENT /SUPPRESSMSGBOXES /LOG=`"$Folder\setup-again.log`""
Expect 'a newer one can take its place while it runs' { (Test-Path "$Folder\setup-again.log") -and -not (Get-Process WriteThen* -ErrorAction Ignore) }
Invoke-Item $Letter
Expect 'which opens documents too' { (Windows).MainWindowTitle -eq $title -and (Windows).Id -ne $before }
Expect 'they close' { Windows | ForEach-Object { $_.CloseMainWindow() | Out-Null }; -not (Get-Process WriteThen -ErrorAction Ignore) }

Start-Plain "`"$Own\unins000.exe`" /VERYSILENT /SUPPRESSMSGBOXES"
Expect 'nothing of it is left' { -not (Test-Path $Own) }
$left = @(Get-ChildItem $Types | Where-Object PSChildName -Like 'WriteThen*')
$left += @('.wn', '.mw' | Where-Object { Test-Path "$Types\$_" })
if ($left) { throw "WRONG the types are left: $left" }
Write-Output 'all right'
