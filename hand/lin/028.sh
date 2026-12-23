# limit=400
xdotool windowactivate $(K); sleep .5
T "Yes, undo all" 1 2; P undone; Obs GetCurrentProgramScene
xdotool windowactivate $(K); C 116 129; KS pcdeck
W | head -40
# panic with real mic
T Panic 1 2; P panic; W; Obs GetCurrentProgramScene; Obs GetInputMute '{"inputName":"Mic/Aux"}'
KS pcpanic
T "Undo all" 1 1; T "Yes, undo all" 1 2; P after; Obs GetCurrentProgramScene; Obs GetInputMute '{"inputName":"Mic/Aux"}'
