; The Windows installer (Setup.exe), built by Inno Setup in GitHub Actions.
; The name and version come in from project_control/__init__.py (see builds.yml):
;   iscc /DAppName=... /DAppVersion=... /DSourceDir=... /DOutputDir=... /DOutputName=... setup.iss
; SourceDir is the folder scripts/build_windows.py makes: Python, the app, its packages.
;
; Installs for this Windows user only, so no admin password is needed.

#ifndef AppName
  #error AppName must be given with /DAppName=
#endif

[Setup]
; Never change AppId: Windows uses it to find the installed app for updates and uninstall.
AppId={{CC195535-3CC8-42D2-94EB-6AA93DB642AF}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppName}
DefaultDirName={autopf}\{#AppName}
DefaultGroupName={#AppName}
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir={#OutputDir}
OutputBaseFilename={#OutputName}
SetupIconFile={#SourceDir}\icon.ico
UninstallDisplayIcon={app}\icon.ico
UninstallDisplayName={#AppName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"
Name: "startup"; Description: "Start {#AppName} when Windows starts"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
; The .cmd files are for the zip; the installer makes proper shortcuts instead.
Source: "{#SourceDir}\*"; DestDir: "{app}"; Excludes: "*.cmd"; Flags: recursesubdirs ignoreversion

[Icons]
Name: "{autoprograms}\{#AppName}"; Filename: "{app}\python\{#AppName}.exe"; Parameters: "-m project_control"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"
Name: "{autoprograms}\{#AppName} - try without OBS"; Filename: "{app}\python\{#AppName}.exe"; Parameters: "-m project_control --fake-obs"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"
Name: "{autodesktop}\{#AppName}"; Filename: "{app}\python\{#AppName}.exe"; Parameters: "-m project_control"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon
Name: "{userstartup}\{#AppName}"; Filename: "{app}\python\{#AppName}.exe"; Parameters: "-m project_control --no-browser"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"; Tasks: startup

[Run]
Filename: "{app}\python\{#AppName}.exe"; Parameters: "-m project_control"; WorkingDir: "{app}"; Description: "{cm:LaunchProgram,{#AppName}}"; Flags: nowait postinstall skipifsilent

[UninstallDelete]
; Python writes cache files next to the app while it runs.
Type: filesandordirs; Name: "{app}\app"
Type: filesandordirs; Name: "{app}\python"
