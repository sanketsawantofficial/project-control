# limit=300
QR 946 213 232; T "Scan the QR" 1 2; T "While using|Only this time" 1 3; P scan; for i in 1 2 3 4 5 6; do W | grep -q "Off air\|Streaming" && break; sleep 2; done; P paired; W | head -12; xdotool windowactivate $(K); KS pcafterpair
