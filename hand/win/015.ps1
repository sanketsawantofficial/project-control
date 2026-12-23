# limit=230
Front; $null=Tap "Done" 1 Button; Zz .6; "-- find a setting"; Keys "^k"; Zz .7; Keys "dark"; Zz .7; WinShot dark; Keys "^a"; Keys "start with windows"; Zz .7; WinShot sww; Keys "{ENTER}"; Zz 1.2; WinShot opened
"-- plan"; Tap "Show plan" 1 TabItem; Zz 1; WinShot plan; Words | sls "Button|ComboBox" | Select -Last 14
"-- small window"; [U]::MoveWindow((App).MainWindowHandle,320,101,800,700,$true)|Out-Null; Zz 1; Tap "Settings" 1 TabItem; Zz .8; WinShot small; Tap "Home" 1 TabItem; Zz .8; WinShot smallhome; [U]::MoveWindow((App).MainWindowHandle,320,101,1280,800,$true)|Out-Null; Zz .8
"-- backups"; Get-Date; $null=Tap "Settings" 1 TabItem; Zz .7; Words | sls "Button" | Select -First 30
