# limit=280
echo "== new address"; sudo ip addr flush dev tap0; sudo ip addr add 192.168.77.2/24 dev tap0; ip -br addr show tap0; till down 60; till up 90; P newaddr; ss -Htn "sport = :8780"
echo "== and back"; sudo ip addr flush dev tap0; sudo ip addr add 192.168.77.1/24 dev tap0; till down 60; till up 90
echo "== OBS closed and opened"; pkill -TERM -x obs; sleep 5; W | sed -n 4,8p; P noobs; LIBGL_ALWAYS_SOFTWARE=1 setsid nohup obs --disable-shutdown-check > /tmp/obs.log 2>&1 < /dev/null & till obs 60; sleep 2; W | sed -n 4,8p
echo "== OBS frozen 30 s"; kill -STOP $(pgrep -x obs); sleep 30; W | sed -n 4,8p; KS obsfrozen; kill -CONT $(pgrep -x obs); sleep 4; W | sed -n 4,8p
echo "== the PC sleeps with OBS and wakes (both frozen 90 s)"; kill -STOP $(pgrep -x obs) $(pgrep -x deck-app); sleep 90; kill -CONT $(pgrep -x obs) $(pgrep -x deck-app); till up 60; sleep 3; W | sed -n 4,8p; ss -Htn state established "dport = :4455"
