# limit=420
T Panic 1 0; T Panic 1 1.5; P dblpanic; W | head -12; T "Undo all" 1 .8; P askundo; T "Yes, undo all" 1 1.5
echo == quick scene taps; adb shell "input tap 540 643; input tap 200 982; input tap 540 982; input tap 540 643; input tap 200 982"; sleep 1.5; Obs GetCurrentProgramScene; P quick; W | sed -n 4,6p
T Controls 1 1; P controls; W | sed -n 14,60p; T Mix 1 1; P mix;  W | sed -n 14,60p
T Sounds 1 1; P sounds; W | sed -n 4,40p
