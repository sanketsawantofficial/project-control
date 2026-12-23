# limit=230
Front; "-- routines"; Keys "{ESC}"; Zz .5; if(Find "Done" 1 Button){$null=Tap "Done" 1 Button; Zz .6}; Tap "Routines" 1 TabItem; Zz 1; WinShot routines; Tap "New routine" 1 Button; Zz 1; WinShot new; Words | sls "Edit|Button" | Select -Last 22
