# limit=420
T Controls 1 1;  T "Save a clip" 1 .2; P clip; T "Mark this moment" 1 .2; P mark; C 116 85; KS homelive; C 116 437; KS statslive; C 116 129
T Panic 1 1.5; T "Done" 1 .8; P afterdone; KS pcafter; T "Undo Panic" 1 1
xy=$(W | grep -m1 'End stream' | cut -d' ' -f1); adb shell input swipe ${xy/,/ } ${xy/,/ } 1500; sleep 1; P end; W | head -30
