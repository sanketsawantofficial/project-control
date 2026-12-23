# limit=420
W | head -5; T Allow 1 1; P live2; T Controls 1 1; T "Go live" 1 1.2; P golivelive; W | head -12; T "Not now" 1 1
C 116 85; KS homelive; C 116 437; KS statslive; C 116 393; KS chapterslive; C 116 129
T Scenes 1 1; T Panic 1 1.5; T "Done" 1 .8; P afterdone; KS pcafter; T "Undo Panic" 1 1.2; P undone; T "Yes" 1 1
