; The PC app's installer, built by Inno Setup in GitHub Actions (apps.yml and
; builds.yml). The name and version come in from product.toml:
;   iscc /DAppName=... /DPublisher=... /DAppVersion=... /DFileVersion=... /DSourceDir=... /DOutputDir=... /DOutputName=... pc-setup.iss
; AppVersion is the version people see, like 1.0.0-beta.1; FileVersion is the same as
; Windows' four numbers, like 1.0.0.101 (scripts/semver.mjs, docs/versions.md).
; SourceDir holds deck-app.exe.
;
; Installs for this Windows user only, so no admin password is needed.

#ifndef AppName
  #error AppName must be given with /DAppName=
#endif
#define Shown AppName
#ifndef Publisher
  #define Publisher AppName
#endif

[Setup]
; Never change AppId: Windows uses it to find the installed app for updates and uninstall.
AppId={{6F2B0E8A-4C1D-4B7E-9A53-2D8C7E1F4A90}
AppName={#Shown}
AppVersion={#AppVersion}
AppVerName={#Shown} {#AppVersion}
#ifdef FileVersion
VersionInfoVersion={#FileVersion}
#endif
VersionInfoProductTextVersion={#AppVersion}
AppPublisher={#Publisher}
DefaultDirName={autopf}\{#AppName}\PC app
DefaultGroupName={#Shown}
DisableProgramGroupPage=yes
; Builds before 0.41.0 said "(new app)" after the name: their Start menu group goes
UsePreviousGroup=no
PrivilegesRequired=lowest
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
; The KreZ mark (plan 4.12), also built into deck-app.exe
SetupIconFile=..\pc\app\app.ico
UninstallDisplayIcon={app}\deck-app.exe
UninstallDisplayName={#Shown}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; The running app is closed by [Code] below (it lives in the tray, where Windows' own
; Restart Manager can't always close it), and opened again after a quiet update
CloseApplications=no

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startup"; Description: "Start {#Shown} when Windows starts"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
; The shortcuts builds before 0.41.0 made, with "(new app)" after the name
Type: filesandordirs; Name: "{autoprograms}\{#AppName} (new app)"
Type: files; Name: "{autoprograms}\{#AppName} (new app).lnk"
Type: files; Name: "{autoprograms}\{#AppName} (new app) - try without OBS.lnk"
Type: files; Name: "{autodesktop}\{#AppName} (new app).lnk"
Type: files; Name: "{userstartup}\{#AppName} (new app).lnk"
; Setups before 0.77.0 started the app with Windows by a shortcut, beside the app's own
; Settings switch: the two started two copies. Now both use the one Run entry below.
Type: files; Name: "{userstartup}\{#Shown}.lnk"

[Files]
Source: "{#SourceDir}\deck-app.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"
Name: "{autoprograms}\{#Shown} - try without OBS"; Filename: "{app}\deck-app.exe"; Parameters: "--practice"; WorkingDir: "{app}"
Name: "{autodesktop}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
; Start with Windows: the same entry the app's Settings switch reads and writes, so the
; switch shows what Setup chose, and the app opens in the tray as the switch does
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "{#AppName}"; ValueData: """{app}\deck-app.exe"" --tray"; Tasks: startup

[Run]
Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#Shown}}"; Flags: nowait postinstall skipifsilent

[Code]
var
  WasRunning: Boolean;

{ Close the running app before its file is replaced: otherwise Windows keeps the file
  locked and Setup stops, as a quiet update did before 0.77.0. Phones, OBS and the
  stream carry on without it. Only this user's copy can be closed without admin. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  Code: Integer;
begin
  Result := '';
  WasRunning := Exec(ExpandConstant('{sys}\cmd.exe'),
    '/C tasklist /FI "IMAGENAME eq deck-app.exe" | find /I "deck-app.exe"',
    '', SW_HIDE, ewWaitUntilTerminated, Code) and (Code = 0);
  if WasRunning then
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM deck-app.exe', '', SW_HIDE,
      ewWaitUntilTerminated, Code);
    Sleep(1000);
  end;
end;

{ After a quiet update, the app comes back as it was: in the tray }
procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if (CurStep = ssPostInstall) and WasRunning and WizardSilent then
    Exec(ExpandConstant('{app}\deck-app.exe'), '--tray', ExpandConstant('{app}'),
      SW_SHOWNORMAL, ewNoWait, Code);
end;

{ Uninstalling also removes "start with Windows", however it was turned on }
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Code: Integer;
begin
  if CurUninstallStep = usUninstall then
  begin
    Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM deck-app.exe', '', SW_HIDE,
      ewWaitUntilTerminated, Code);
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run',
      '{#AppName}');
  end;
  { What stays behind, said once: a quiet uninstall says nothing }
  if (CurUninstallStep = usPostUninstall) and not UninstallSilent then
    MsgBox('Your decks, sounds and settings are kept on this PC, in case you install {#Shown} again.'
      + #13#10#13#10 + 'To remove them too, delete this folder:' + #13#10
      + ExpandConstant('{userappdata}\project-control'), mbInformation, MB_OK);
end;
