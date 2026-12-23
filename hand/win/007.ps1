# limit=230
Front; Keys "{ESC}"; if(Find "Got it"){Tap "Got it"}; Tap "Deck" 1 TabItem; Zz 1; Shot full; if(!(Find "Edit deck")){ Click 1000 700; Zz .5; Tap "Deck" 1 TabItem; Zz 1 }; WinShot deck; Tap "Undo Panic" 1 Button; Zz 1; WinShot ask; Words | select -last 12
Tap "Edit deck"; Zz 1; WinShot edit; if(Find "Got it"){Tap "Got it"}; Tap "Just chatting" 1 Button; Zz .8; WinShot picked; Words | Select -Last 24
