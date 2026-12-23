# limit=280
kill -CONT $(pgrep -x obs) $(pgrep -x deck-app); ip -br addr show tap0; sudo ip addr flush dev tap0; sudo ip addr add 192.168.77.1/24 dev tap0; pkill -TERM -x deck-app; sleep 2; Pc; sleep 3
T "Look again" 1 7; W | head; T "runner" 1 3; KS ask; C 795 516 1 3; KS paired; P paired; W | head -40
