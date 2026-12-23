# limit=290
ss -tn | grep 8780 | head; ip -br a; ip route | head -5
Sc() { Obs GetCurrentProgramScene | grep -o '"currentProgramSceneName":"[^"]*"' | cut -d'"' -f4; }
IF=$(ip -br a | awk '/^(tap|br|virbr|wifi|en|eth)/{print $1}'); echo ifs $IF
Slow() { for d in lo $IF; do sudo tc qdisc del dev ${d%@*} root 2>/dev/null; done; [ -n "$1" ] && for d in lo $IF; do d=${d%@*}; sudo tc qdisc add dev $d root handle 1: prio && sudo tc qdisc add dev $d parent 1:3 handle 30: netem $1; for v in "ip" "ipv6"; do for w in dport sport; do m=ip; [ $v = ipv6 ] && m=ip6; sudo tc filter add dev $d protocol $v parent 1:0 prio $([ $v = ip ] && echo 1 || echo 2) u32 match $m $w 8780 0xffff flowid 1:3; done; done; done; }
Tap() { local want=$1 xy=$2 t0=$(now) s; adb shell input tap $xy & for i in $(seq 200); do s=$(Sc); [ "$s" = "$want" ] && break; done; printf '%s %.2f s; ' "$s" $(echo "$(now)-$t0"|bc); wait; }
Try() { echo; echo "== $1"; for k in 1 2 3; do Tap "BRB" "540 654"; Tap "Gameplay" "200 993"; done; }
Slow "delay 100ms 30ms loss 1%"; Try "100 ms, 1% lost"; Slow "delay 300ms 100ms loss 5%"; Try "300 ms, 5% lost"; P slow
Slow "rate 64kbit delay 200ms"; Try "64 kbit/s"; adb shell am force-stop $PKG; sleep 1; go 0; till up 60; sleep 6; P slowopen; sudo tc -s qdisc show | grep -A2 netem | head -12; Slow ""
