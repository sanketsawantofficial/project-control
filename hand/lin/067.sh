# limit=200
pgrep -a deck-app | cut -c1-60; T "Pair again" 1 2; P pairagain; W | head -8; T "Scan the QR" 1 5; P again; W | sed -n 2,4p; xdotool windowactivate $(K); KS pcopen
