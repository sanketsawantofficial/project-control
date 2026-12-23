# limit=200
Front; if(Find "Got it"){Tap "Got it"}; Obs GetCurrentProgramScene '{}'; Chord 0x11 0x12 0x50; Zz 2; Obs GetCurrentProgramScene '{}' GetInputMute '{"inputName":"Mic"}'; Front; WinShot panic; Words | Select -Last 16; Tap "Undo Panic"; Zz 1; WinShot ask; if(Find "Yes, undo"){Tap "Yes, undo"}else{Tap "Undo Panic"}; Zz 2; Obs GetCurrentProgramScene '{}' GetInputMute '{"inputName":"Mic"}'; WinShot undone
Obs SetInputMute '{"inputName":"Mic","inputMuted":true}'; Zz 1; WinShot muted; Obs SetInputMute '{"inputName":"Mic","inputMuted":false}'
