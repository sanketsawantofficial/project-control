# limit=150
Get-Content C:\build.txt | sls "error|Finished|denied"; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}' SetInputMute '{"inputName":"Mic","inputMuted":false}'
Start-Process C:\second\pc\target\release\deck-app.exe; Zz 8; Front; Keys "^k"; Zz .8; Keys "routines{ENTER}"; Zz 1.5
Obs SetCurrentProgramScene '{"sceneName":"BRB"}' sleep 1500 GetInputMute '{"inputName":"Mic"}'; Zz 1; Shot ran; Get-ChildItem "$DATA\pc\muted-mics.json" | % { "file: $(Get-Content $_)" }
Words | ? { $_ -match "Mic |mic" } | select -First 12
Obs SetInputMute '{"inputName":"Mic","inputMuted":false}' sleep 1000 GetInputMute '{"inputName":"Mic"}'; Zz .5; "file still there: $(Test-Path "$DATA\pc\muted-mics.json")"
Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}'
