# limit=420
xdotool windowactivate $(K); xdotool windowmove $(K) 0 0; sleep .3; C 1165 700
T Controls 1 1; T "Go live" 1 1.2; T "Test my mic" 1 1.5; P mictest; sleep 5; P mictest2; adb shell input swipe 540 1700 540 500 200; sleep .7; T "Go live anyway" 1 .7; P count; sleep 6; P live; Obs GetStreamStatus; KS pclive; W | sed -n 3,20p
T Controls 1 1; T "Go live" 1 1; P golivewhenlive; W | sed -n 1,12p; 
