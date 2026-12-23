# limit=420
xy="540 1336"; adb shell input tap $xy; sleep 1; P quicktap; adb shell input swipe $xy $xy 900; sleep .5; P half; adb shell input swipe $xy $xy 3000; sleep 1.5; P ended; W | head -30; Obs GetStreamStatus; C 116 393; KS chapters; C 116 85; KS home
T "Undo all" 1 1; T "Yes, undo all" 1 1; T Done 1 1; P end
