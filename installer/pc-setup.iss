; The PC app's installer, built by Inno Setup in GitHub Actions (apps.yml and
; builds.yml). The name and version come in from product.toml:
;   iscc /DAppName=... /DAppVersion=... /DSourceDir=... /DOutputDir=... /DOutputName=... pc-setup.iss
; SourceDir holds deck-app.exe. If the first Python app is still installed, Setup removes
; it first (its Start menu shortcuts had the same names); its deck file stays, for the
; app to bring the decks over.
;
; Installs for this Windows user only, so no admin password is needed.

#ifndef AppName
  #error AppName must be given with /DAppName=
#endif
#define Shown AppName

[Setup]
; Never change AppId: Windows uses it to find the installed app for updates and uninstall.
; It differs from the first Python app's, so each has its own entry in Installed apps.
AppId={{6F2B0E8A-4C1D-4B7E-9A53-2D8C7E1F4A90}
AppName={#Shown}
AppVersion={#AppVersion}
AppVerName={#Shown} {#AppVersion}
AppPublisher={#AppName}
DefaultDirName={autopf}\{#AppName}\PC app
DefaultGroupName={#Shown}
DisableProgramGroupPage=yes
; Builds before 0.41.0 said "(new app)" after the name: their Start menu group goes
UsePreviousGroup=no
PrivilegesRequired=lowest
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
UninstallDisplayIcon={app}\deck-app.exe
UninstallDisplayName={#Shown}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes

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

[Files]
Source: "{#SourceDir}\deck-app.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"
Name: "{autoprograms}\{#Shown} - try without OBS"; Filename: "{app}\deck-app.exe"; Parameters: "--practice"; WorkingDir: "{app}"
Name: "{autodesktop}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Tasks: desktopicon
Name: "{userstartup}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Tasks: startup

[Run]
Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#Shown}}"; Flags: nowait postinstall skipifsilent

[Code]
// The first Python app, if this Windows user still has it: removed quietly before the
// files go in, so its uninstaller can never take this app's shortcuts with it later.
const
  OldApp = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{CC195535-3CC8-42D2-94EB-6AA93DB642AF}_is1';

procedure RemoveOldApp();
var
  Uninstaller: String;
  Code: Integer;
begin
  if RegQueryStringValue(HKCU, OldApp, 'UninstallString', Uninstaller) then
    Exec(RemoveQuotes(Uninstaller), '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART', '', SW_HIDE, ewWaitUntilTerminated, Code);
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    RemoveOldApp();
end;
