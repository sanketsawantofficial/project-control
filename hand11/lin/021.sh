# limit=290
echo "== new address"; sudo ip addr flush dev tap0; sudo ip addr add 192.168.77.2/24 dev tap0; till down 60; till up 90; P newaddr; ss -Htn "sport = :8780"
echo "== and back"; sudo ip addr flush dev tap0; sudo ip addr add 192.168.77.1/24 dev tap0; till down 60; till up 90
