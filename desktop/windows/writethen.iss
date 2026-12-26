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
; It installs at once: there is nothing that anybody has to choose. /DIR= still names another folder.
DisableDirPage=yes
DisableReadyPage=yes
; Nobody closes WriteThen but itself: see the end.
CloseApplications=no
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
en.IsOpen=WriteThen is open.%n%nClick OK to close it. If something is not saved, WriteThen first asks what to do with it.
nl.IsOpen=WriteThen is nog open.%n%nKlik op OK om het te sluiten. Als er iets niet is bewaard, vraagt WriteThen eerst wat je daarmee wilt.

[Files]
Source: "{#From}\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\WriteThen"; Filename: "{app}\WriteThen.exe"
; Who has thrown it away does not get it back with the next version.
Name: "{autodesktop}\WriteThen"; Filename: "{app}\WriteThen.exe"; Check: IsNew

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

; Windows does not let a program be replaced or removed while it runs. So whoever has WriteThen open is told, and it
; quits as by its own command, with its question about what is not saved (desktop/src/windows/first.rs).
[Code]
const
  QUIT = $8001;
  CLOSE = $0010;
  CLICKED = $BD11; { What a button of Inno Setup's hears when it is clicked. }
  RUNS = 258; { What a wait for it ends with. }

var
  Before: String; { The program that is there already, or nothing. }

function FindWindowEx(Parent, After: HWND; ClassName: String; Name: LongWord): HWND;
  external 'FindWindowExW@user32.dll stdcall';
function GetWindowThreadProcessId(Window: HWND; var Process: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function SendMessageTimeout(Window: HWND; Message, First, Second, How, Time: LongWord; var Answer: DWORD): LongWord;
  external 'SendMessageTimeoutW@user32.dll stdcall';
function AllowSetForegroundWindow(Process: DWORD): BOOL;
  external 'AllowSetForegroundWindow@user32.dll stdcall';
procedure SwitchToThisWindow(Window: HWND; Restores: BOOL);
  external 'SwitchToThisWindow@user32.dll stdcall';
function OpenProcess(Access: DWORD; Inherits: BOOL; Process: DWORD): THandle;
  external 'OpenProcess@kernel32.dll stdcall';
function QueryFullProcessImageName(Process: THandle; Flags: DWORD; Name: String; var Length: DWORD): BOOL;
  external 'QueryFullProcessImageNameW@kernel32.dll stdcall';
function WaitForSingleObject(Process: THandle; Time: DWORD): DWORD;
  external 'WaitForSingleObject@kernel32.dll stdcall';
function CloseHandle(Process: THandle): BOOL;
  external 'CloseHandle@kernel32.dll stdcall';

{ The process that runs from this file, and the window by which it is found; 0 if there is none. One from another
  folder, or from the Store, is in nobody's way. }
function Running(const Exe: String; var Window: HWND): THandle;
var
  Process, Length: DWORD;
  Name: String;
begin
  Window := 0;
  while True do begin
    Result := 0;
    Window := FindWindowEx(HWND(-3), Window, 'WriteThen.First', 0);
    if Window = 0 then
      exit;
    GetWindowThreadProcessId(Window, Process);
    { To wait for it, and to ask its name. }
    Result := OpenProcess($00101000, False, Process);
    if Result <> 0 then begin
      Length := 1000;
      SetLength(Name, Length);
      if QueryFullProcessImageName(Result, 0, Name, Length) then
        if CompareText(Copy(Name, 1, Length), Exe) = 0 then
          exit;
      CloseHandle(Result);
    end;
  end;
end;

{ Has it quit, or only asks: whether it still asks what is to be done with changes. }
function Asks(Window: HWND; Quits: LongWord): Boolean;
var
  Answer: DWORD;
begin
  Answer := 0;
  SendMessageTimeout(Window, QUIT, Quits, 0, 2, 5000, Answer);
  Result := Answer = 1;
end;

{ An older one does not know that: each window closes by itself then. }
procedure CloseWindows(Process: DWORD);
var
  Window: HWND;
  Its: DWORD;
begin
  Window := 0;
  while True do begin
    Window := FindWindowEx(0, Window, 'WriteThen', 0);
    if Window = 0 then
      exit;
    GetWindowThreadProcessId(Window, Its);
    if Its = Process then begin
      SwitchToThisWindow(Window, True);
      PostMessage(Window, CLOSE, 0, 0);
    end;
  end;
end;

{ Has the program closed, if the user agrees: whether it is. }
function Closed(const Exe: String; Silent: Boolean): Boolean;
var
  Program_: THandle;
  Window: HWND;
  Process: DWORD;
  Left, Most: Integer;
begin
  Program_ := Running(Exe, Window);
  Result := Program_ = 0;
  if Result then
    exit;
  GetWindowThreadProcessId(Window, Process);
  while not Result and (SuppressibleMsgBox(CustomMessage('IsOpen'), mbInformation, MB_OKCANCEL, IDOK) = IDOK) do begin
    { It may come to the front with its question. }
    AllowSetForegroundWindow(Process);
    Most := 50;
    if not Asks(Window, 1) then begin
      Most := 200;
      CloseWindows(Process);
    end;
    { As long as it asks, and then for some seconds, in tenths. }
    Left := Most;
    while (Left > 0) and not Result do begin
      Result := WaitForSingleObject(Program_, 100) <> RUNS;
      if Silent or not Asks(Window, 0) then
        Left := Left - 1
      else
        Left := Most;
    end;
    { Nobody is there to answer. }
    if Silent then
      break;
  end;
  if not Result then
    Log('WriteThen is still open.');
  CloseHandle(Program_);
end;

function IsNew: Boolean;
begin
  Result := Before = '';
end;

function InitializeSetup: Boolean;
begin
  if RegQueryStringValue(HKA, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\org.writethen.WriteThen_is1',
      'InstallLocation', Before) then
    Before := AddBackslash(Before) + 'WriteThen.exe';
  Result := IsNew or Closed(Before, WizardSilent);
end;

{ Inno Setup shows its page "Ready to Install" all the same when no other comes before it: on with it. }
procedure CurPageChanged(Page: Integer);
begin
  if (Page = wpReady) and not WizardSilent then
    PostMessage(WizardForm.NextButton.Handle, CLICKED, 0, 0);
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
begin
  if (Step = usAppMutexCheck) and not Closed(ExpandConstant('{app}\WriteThen.exe'), UninstallSilent) then
    Abort;
end;
