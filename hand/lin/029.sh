# limit=420
xdotool windowactivate $(K)
T "Mic on" 1 1.5; P micoff; W | tail -3; KS pcmic; Obs GetInputMute '{"inputName":"Mic/Aux"}'; T "Mic" 1 1; W | tail -3
echo == close obs; pkill -x obs; sleep 2; P obsclosed2s; sleep 3; W | head -14; W | tail -3
T Gameplay 1 1.2; P tapclosed; W | head -8
T Panic 1 1.5; P panicclosed; W; KS pcclosed
