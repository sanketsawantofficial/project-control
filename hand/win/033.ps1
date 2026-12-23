"boot $(& $adb shell getprop sys.boot_completed)"; Get-Content C:\t\emu.log -Tail 3; python C:\t\pose.py -1.9 0.32 3.4 0 -150 0
Front; Tap "Got it"; Zz .3; Tap "Phones"; Zz 1; Pg "phones" 40; Tap "Add a phone"; Pg addphone 40
Get-ChildItem $DATA\pc -Name -Recurse | Select -First 20
