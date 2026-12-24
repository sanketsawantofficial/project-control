# limit=150
Front; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}' sleep 1500 GetInputMute '{"inputName":"Mic"}' SetCurrentProgramScene '{"sceneName":"BRB"}' sleep 1500 GetInputMute '{"inputName":"Mic"}'; Zz 1; Shot ran
Tap "New routine"; Zz 1.5; Shot new; Words | ? { $_ -match " (\d{3,4}),(\d+) " -and [int]$Matches[1] -gt 560 } | select -First 60
