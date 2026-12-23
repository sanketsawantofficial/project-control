# limit=300
Obs StopRecord '{}'; Front; Keys "^k"; Zz .8; WinShot find; Type "panic"; Zz .8; WinShot findpanic; Words | Select -Last 20; Keys "^a"; Type "zzzz"; Zz .6; WinShot findnone; Keys "^a"; Type "dark"; Zz .6; WinShot finddark; Keys "{ESC}"; Zz .3
Tap "Home"; Zz .5; Tap "Arrange"; Zz .8; WinShot arrange; Words | Select -Skip 40; Tap "Done" 1 Button; Zz .5; Wheel 1070 700 -20; Zz .5; WinShot homedown
