# limit=300
T "Not now" 1 .7; T "Panic: hide" 1 1.5; P hidden; Obs GetCurrentProgramScene '{}' GetInputMute '{"inputName":"Mic/Aux"}' | cut -c1-90; KS pcpanic; T "Undo all" 1 1; T "Yes, undo all" 1 1.5; P undone; Obs GetCurrentProgramScene '{}' | cut -c1-90
T "Controls" 1 1; P controls; W | sed -n 14,40p; adb shell input swipe 950 389 150 389 400; sleep 1; P row; T "Levels" 1 1.2; P levels; T "Panic: hide" 1 1.2; T "Undo all" 1 1; T "Yes, undo all" 1 1.5; P samepage; adb shell input swipe 150 389 950 389 400; T "Scenes" 1 1.2; P scenes
xdotool key ctrl+alt+p; sleep 1.5; Obs GetCurrentProgramScene '{}' | cut -c1-90; KS hot; C 1192 240 1 1; KS ask; C 1192 240 1 2; KS undone
