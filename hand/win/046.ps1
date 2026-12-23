Obs StartRecord '{}' sleep 1500 ToggleRecordPause '{}' sleep 800 GetRecordStatus '{}' PauseRecord '{}' sleep 500 GetRecordStatus '{}' StopRecord '{}'
Front; Tap "Mix" 1 TabItem; Zz .5; WinShot mix; Words | sls "Button .*152|Slider|Fade|sound"; Tap "Countdown"; Zz 2; WinShot cd; Tap "Mute everywhere"; Zz 1; Words | sls "Text .*,753"; Tap "Mute all"; Zz 1;  Words | sls "Text .*,753"; WinShot mute
Tap "Sounds" 1 TabItem; Zz .7; WinShot sounds; Tap "Chat" 2 TabItem; Zz .6; WinShot chat; Tap "More"; Zz .6; WinShot more
