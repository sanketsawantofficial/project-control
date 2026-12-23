# limit=240
# The OBS page: each key, then what OBS itself says
Front; Zz .5
Try-Key "BRB"; Try-Key "Last scene"; Obs GetCurrentProgramScene
Try-Key "Mic at 30"; Obs GetInputVolume '{"inputName":"Mic"}'
Try-Key "Use Cut"; Obs GetCurrentSceneTransition; Try-Key "Use Fade"; Obs GetCurrentSceneTransition
Try-Key "Add a round"; Try-Key "Add a round"; Try-Key "Round on stream"; Obs GetInputSettings '{"inputName":"Score"}'
Try-Key "Refresh alerts"; Try-Key "Picture" 2; dir "$env:USERPROFILE\Pictures" -Recurse -File | % { "$($_.FullName) $($_.Length)" }
Obs GetReplayBufferStatus; Try-Key "Save a clip"; Try-Key "Replay buffer" 3; Obs GetReplayBufferStatus; Zz 4; Try-Key "Save a clip" 3; dir C:\t\vid | % { "$($_.Name) $($_.Length)" }; WinShot obs; Try-Key "Replay buffer" 3; Obs GetReplayBufferStatus
Try-Key "Zzz none"
