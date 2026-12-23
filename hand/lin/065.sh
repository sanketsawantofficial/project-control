# limit=300
xdotool windowactivate $(K); C 1219 759; C 116 85; KS homequiet; T "Mic on" 1 1.5; (ffmpeg -loglevel error -f lavfi -i "sine=frequency=300:duration=14" -ac 1 -ar 48000 -f wav - | paplay --device=micsink) & sleep 8; P guard; W | head -30; KS homeguard; wait %1; sleep 3; P guardafter; T "Mic" 1 1.2; T "Mic muted" 1 1
Obs GetInputMute '{"inputName":"Mic/Aux"}'
