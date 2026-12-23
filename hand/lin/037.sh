# limit=420
adb shell input tap 540 1312; sleep 1; P live2; T Controls 1 1; T "Go live" 1 1.2; P golivelive; W | head -12; T "Not now" 1 1
T Scenes 1 1; T Panic 1 1.5; T "Done" 1 .8; P afterdone; C 116 129; KS pcafter; C 116 85; KS pcafterhome; T "Undo Panic" 1 1.2; P undone; T "Yes" 1 1; W | tail -4
