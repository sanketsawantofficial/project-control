# limit=300
T "Skip" 1 3; P aftertour; W | grep -i "notif\|allow" ; T "Allow$" 1 1.5; T "Panic: hide" 1 3; P hidden; KS pcpanic; W | grep -i "hidden\|undo\|yes\|back" ; xdotool key ctrl+z; KS pc3
