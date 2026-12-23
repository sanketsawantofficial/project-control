# limit=300
Front; "app: $((App).Id)"; $null=Tap "Settings" 1 TabItem; Zz 1; if(!(Find "Check for updates" 1 Button)){$null=Tap "Starting and updates" 1 Button; Zz 1}; Tap "Check for updates" 1 Button; Zz 10; WinShot upd; Words | sls "beta|pdate|Download" 
Tap "Home" 1 TabItem; Zz 1.5; WinShot home; Words | sls "beta|Download|new|Later|update"
"-- Download on beta.10's card"; Tap "Download" 1 Button; Zz 4; "app after Download: $((App).Id)"; Get-ChildItem $DATA\pc -File | % Name; gc $DATA\pc\crash.txt -EA SilentlyContinue | Select -First 6; Shot after; Get-Process msedge -EA SilentlyContinue | Select -First 2 | % ProcessName
