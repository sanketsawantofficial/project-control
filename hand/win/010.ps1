# limit=300
Stop-Process -Name msedge -Force -EA SilentlyContinue; Zz 1; Front; $null=Tap "Settings" 1 TabItem; Zz 1; $null=Tap "Starting and updates" 1 Button; Zz 1.5; WinShot upd; Words | sls "newest|latest|beta\.|Check for|checked"
Tap "Start with Windows" 1 Button; Zz 2; "app: $((App).Id)"; Words | sls "Start with Windows \["; Tap "Start with Windows" 1 Button; Zz 1
$null=Tap "About" 1 Button; Zz 1.2; foreach($b in "Guide","What's new"){Tap $b 1 Button; Zz 4; "app: $((App).Id)"; Front; Zz .5}; Words | sls "beta"; ls $DATA\pc\crash.txt -EA SilentlyContinue | % LastWriteTimeUtc
(Get-CimInstance Win32_Process -Filter "name='msedge.exe'").CommandLine | sls -o "https://krez[^ `"]*" | % { $_.Matches.Value } | Sort -Unique
