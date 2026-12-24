# limit=140
Get-Content C:\build.txt | sls "error|warning: unused|Finished|denied"; Start-Process C:\second\pc\target\release\deck-app.exe; Zz 7; Front; Keys "^k"; Zz .6; Keys "backup{ENTER}"; Zz 1.8; Tap "Every deck"; Zz 2.5; Shot dialog; Click 1300 700; Zz .8; Shot clicked; "in front: $(FrontName)"
Keys "{ESC}"; Zz 1; "after Esc: $(FrontName)"; Click 1360 356; Zz .3; Keys "pass-for-9"; Zz .3; Shot works
