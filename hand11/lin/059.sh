# limit=290
Sc() { Obs GetCurrentProgramScene | grep -o '"currentProgramSceneName":"[^"]*"' | cut -d'"' -f4; }
sudo modprobe ifb numifbs=1 2>&1 | head -2; sudo ip link add ifb0 type ifb 2>/dev/null; sudo ip link set ifb0 up
Off() { sudo tc qdisc del dev tap0 root 2>/dev/null; sudo tc qdisc del dev tap0 ingress 2>/dev/null; sudo tc qdisc del dev ifb0 root 2>/dev/null; }
Slow() { Off; [ -n "$1" ] && { sudo tc qdisc add dev tap0 root netem $1; sudo tc qdisc add dev tap0 handle ffff: ingress; sudo tc filter add dev tap0 parent ffff: protocol all u32 match u32 0 0 action mirred egress redirect dev ifb0; sudo tc qdisc add dev ifb0 root netem $1; }; }
Tap() { local want=$1 xy=$2 t0=$(now) s; adb shell input tap $xy & for i in $(seq 300); do s=$(Sc); [ "$s" = "$want" ] && break; done; printf '%s %.2f s; ' "$s" $(echo "$(now)-$t0"|bc); wait; }
Try() { echo; echo "== $1"; for k in 1 2 3; do Tap "BRB" "540 654"; Tap "Gameplay" "200 993"; done; }
Slow "delay 50ms 15ms loss 1%"; ping -c5 -q 192.168.77.61 | tail -1; Try "100 ms there and back, 1% lost"; Slow "delay 200ms 60ms loss 5%"; ping -c5 -q 192.168.77.61 | tail -1; Try "400 ms, 5% lost"; adb shell input tap 540 654; sleep .15; P waits; sleep 2; P slow
Slow "rate 64kbit delay 100ms"; Try "64 kbit/s"; adb shell am force-stop $PKG; sleep 1; go 0; till up 60; for i in 1 2 3; do sleep 1; P open$i; done; Slow "delay 50ms loss 30%"; Try "30% lost"; up && echo still on; Off
