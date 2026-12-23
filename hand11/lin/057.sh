# limit=290
adb shell settings put secure enabled_accessibility_services '""'; adb shell settings put secure accessibility_enabled 0; sleep 1
T "Undo all" 1 1; T "Yes, undo all" 1 2; P base
Sc() { Obs GetCurrentProgramScene | grep -o '"currentProgramSceneName":"[^"]*"' | cut -d'"' -f4; }
Slow() { sudo tc qdisc del dev lo root 2>/dev/null; [ -n "$1" ] && { sudo tc qdisc add dev lo root handle 1: prio && sudo tc qdisc add dev lo parent 1:3 handle 30: netem $1 && sudo tc filter add dev lo protocol ip parent 1:0 prio 1 u32 match ip dport 8780 0xffff flowid 1:3 && sudo tc filter add dev lo protocol ip parent 1:0 prio 1 u32 match ip sport 8780 0xffff flowid 1:3; }; }
Tap() { local want=$1 xy=$2 t0=$(now) s; adb shell input tap $xy & for i in $(seq 200); do s=$(Sc); [ "$s" = "$want" ] && break; done; printf '%s %.2f s; ' "$s" $(echo "$(now)-$t0"|bc); wait; }
Try() { echo; echo "== $1"; for k in 1 2 3; do Tap "BRB" "540 654"; Tap "Gameplay" "200 993"; done; }
Try "as it is"; Slow "delay 100ms 30ms loss 1%"; Try "100 ms, 1% lost"; Slow "delay 300ms 100ms loss 5%"; Try "300 ms, 5% lost"; P slow
Slow "rate 64kbit delay 200ms"; Try "64 kbit/s"; adb shell am force-stop $PKG; sleep 1; go 0; till up 60; sleep 6; P slowopen; Slow ""; sudo tc qdisc show dev lo
