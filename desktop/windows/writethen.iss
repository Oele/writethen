; The installer, for Inno Setup 6: it installs for the user who runs it, and asks for no administrator.
; build.sh gives it Version, as 0.1.BUILD, and the folder From with what goes in; To is its own name.

[Setup]
AppId=org.writethen.WriteThen
AppName=WriteThen
AppVersion={#Version}
AppVerName=WriteThen {#Version}
AppPublisher=WriteThen contributors
AppPublisherURL=https://github.com/Oele/writethen
AppSupportURL=https://github.com/Oele/writethen/issues
VersionInfoVersion={#Version}
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
DefaultDirName={autopf}\WriteThen
DisableProgramGroupPage=yes
ChangesAssociations=yes
UninstallDisplayIcon={app}\WriteThen.exe
SetupIconFile=writethen.ico
WizardStyle=modern
SolidCompression=yes
OutputDir=.
OutputBaseFilename={#To}
; It speaks the language of Windows, without a question.
ShowLanguageDialog=no

[Languages]
Name: en; MessagesFile: "compiler:Default.isl"
Name: nl; MessagesFile: "compiler:Languages\Dutch.isl"

[CustomMessages]
en.DocumentOf=%1 document
nl.DocumentOf=%1-document

[Tasks]
Name: desktop; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Files]
Source: "{#From}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\WriteThen"; Filename: "{app}\WriteThen.exe"
Name: "{autodesktop}\WriteThen"; Filename: "{app}\WriteThen.exe"; Tasks: desktop

; What it opens. Windows asks the user where another program opens these too.
[Registry]
Root: HKA; Subkey: "Software\Classes\.wn"; ValueType: none; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.wn\OpenWithProgids"; ValueType: string; ValueName: "WriteThen.wn"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\WriteThen.wn"; ValueType: string; ValueName: ""; ValueData: "{cm:DocumentOf,WriteThen}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\WriteThen.wn\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\WriteThen.exe,0"
Root: HKA; Subkey: "Software\Classes\WriteThen.wn\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\WriteThen.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.mw"; ValueType: none; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.mw\OpenWithProgids"; ValueType: string; ValueName: "WriteThen.mw"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\WriteThen.mw"; ValueType: string; ValueName: ""; ValueData: "{cm:DocumentOf,MacWrite}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\WriteThen.mw\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\WriteThen.exe,0"
Root: HKA; Subkey: "Software\Classes\WriteThen.mw\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\WriteThen.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.rtf"; ValueType: none; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.rtf\OpenWithProgids"; ValueType: string; ValueName: "WriteThen.rtf"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\WriteThen.rtf"; ValueType: string; ValueName: ""; ValueData: "{cm:DocumentOf,RTF}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\WriteThen.rtf\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\WriteThen.exe,0"
Root: HKA; Subkey: "Software\Classes\WriteThen.rtf\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\WriteThen.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.docx"; ValueType: none; Flags: uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.docx\OpenWithProgids"; ValueType: string; ValueName: "WriteThen.docx"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\WriteThen.docx"; ValueType: string; ValueName: ""; ValueData: "{cm:DocumentOf,Word}"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\WriteThen.docx\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\WriteThen.exe,0"
Root: HKA; Subkey: "Software\Classes\WriteThen.docx\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\WriteThen.exe"" ""%1"""

[UninstallDelete]
; What WebView2 keeps for itself. Preferences and copies of what was not saved stay.
Type: filesandordirs; Name: "{localappdata}\WriteThen\web"

[Run]
Filename: "{app}\WriteThen.exe"; Description: "{cm:LaunchProgram,WriteThen}"; Flags: nowait postinstall skipifsilent
