; The new PC app's installer (docs/rebuild.md, R3g), built by Inno Setup in GitHub
; Actions (new-apps.yml). The name and version come in from project_control/__init__.py:
;   iscc /DAppName=... /DAppVersion=... /DSourceDir=... /DOutputDir=... /DOutputName=... pc-setup.iss
; SourceDir holds deck-app.exe. Until the switch (R6) it installs beside the current app,
; under its own name and folder, so the two never touch each other.
;
; Installs for this Windows user only, so no admin password is needed.

#ifndef AppName
  #error AppName must be given with /DAppName=
#endif
#define Shown AppName + " (new app)"

[Setup]
; Never change AppId: Windows uses it to find the installed app for updates and uninstall.
; It differs from the current app's, so each has its own entry in Installed apps.
AppId={{6F2B0E8A-4C1D-4B7E-9A53-2D8C7E1F4A90}
AppName={#Shown}
AppVersion={#AppVersion}
AppVerName={#Shown} {#AppVersion}
AppPublisher={#AppName}
DefaultDirName={autopf}\{#Shown}
DefaultGroupName={#Shown}
DisableProgramGroupPage=yes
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

[Files]
Source: "{#SourceDir}\deck-app.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"
Name: "{autoprograms}\{#Shown} - try without OBS"; Filename: "{app}\deck-app.exe"; Parameters: "--practice"; WorkingDir: "{app}"
Name: "{autodesktop}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Tasks: desktopicon
Name: "{userstartup}\{#Shown}"; Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Tasks: startup

[Run]
Filename: "{app}\deck-app.exe"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#Shown}}"; Flags: nowait postinstall skipifsilent
