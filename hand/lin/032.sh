# limit=420
xdotool windowactivate $(K); C 380 162; KS pccontrols
T "Undo Panic" 1 1.5; P undo; T "Yes" 1 1
T Controls 1 1; T "Recording on/off" 1 2; P rec; W | sed -n 4,6p; T "Mark this moment" 1 1; P mark; T "Pause recording" 1 1.5; P pause; Obs GetRecordStatus; T "Recording on/off" 1 2; Obs GetRecordStatus; P stop
T "End stream" 1 1; P endtap; T "Go live" 1 1.5; P golive; W | head -40
