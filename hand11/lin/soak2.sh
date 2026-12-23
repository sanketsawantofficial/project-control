#!/bin/bash
# Three hours live: OBS streams to this computer, the phone stays on its deck. Every 20 s: is the phone signed in.
# Every 3 min: two scene keys tapped and timed, memory and CPU. Every 30 min the phone's Wi-Fi goes for 12 s on purpose.
. /tmp/lib.sh
R=$HOME/work/project-control/project-control/hand11/lin
end=$(( $(date +%s) + 10800 )); drops=0; meant=0; was=1; n=0; pid=$(pgrep -x deck-app); cpu() { awk '{print $14+$15}' /proc/$(pgrep -x deck-app)/stat; }; c0=$(cpu); t0=$(date +%s)
echo "start $(date -u +%T) pc pid $pid"
while [ $(date +%s) -lt $end ]; do
  if up; then [ $was = 0 ] && echo "$(date -u +%T) back"; was=1; else [ $was = 1 ] && { drops=$((drops+1)); echo "$(date -u +%T) DROP $drops"; }; was=0; fi
  if [ $((n%9)) = 0 ]; then
    taps=$(node $R/taps.cjs "BRB:$1;Gameplay:$2")
    c=$(cpu); t=$(date +%s)
    echo "$(date -u +%T) taps ms $taps | pc $(awk '/VmRSS/{print int($2/1024)}' /proc/$(pgrep -x deck-app)/status) MB cpu $(echo "scale=2; ($c-$c0)/($t-$t0+1)" | bc)% of a core | phone $(adb shell dumpsys meminfo $PKG 2>/dev/null | awk '/TOTAL PSS/{print int($3/1024)}') MB pid $(adb shell pidof $PKG)"; c0=$c; t0=$t
  fi
  n=$((n+1))
  if [ $((n%90)) = 0 ]; then meant=$((meant+1)); echo "$(date -u +%T) Wi-Fi off on purpose $meant"; adb shell svc wifi disable; sleep 12; adb shell svc wifi enable; s=$(date +%s.%N); till up 90; [ $? = 0 ] && was=1; else sleep 20; fi
done
echo "end $(date -u +%T) drops $drops, on purpose $meant, pid $(pgrep -x deck-app)"
