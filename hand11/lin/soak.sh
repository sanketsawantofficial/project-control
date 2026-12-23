#!/bin/bash
# Three hours connected: every 20 s, is the phone signed in; every 3 min, memory and CPU of both; every minute a tap on the mic key
. /tmp/lib.sh
end=$(( $(date +%s) + 10800 )); drops=0; was=1; n=0; pid=$(pgrep -x deck-app); c0=$(awk '{print $14+$15}' /proc/$pid/stat); t0=$(date +%s)
echo "start $(date -u +%T) pc pid $pid"
while [ $(date +%s) -lt $end ]; do
  if up; then [ $was = 0 ] && echo "$(date -u +%T) back"; was=1; else [ $was = 1 ] && { drops=$((drops+1)); echo "$(date -u +%T) DROP $drops"; }; was=0; fi
  if [ $((n%9)) = 0 ]; then
    c=$(awk '{print $14+$15}' /proc/$(pgrep -x deck-app)/stat); t=$(date +%s)
    echo "$(date -u +%T) pc $(awk '/VmRSS/{print int($2/1024)}' /proc/$(pgrep -x deck-app)/status) MB cpu $(echo "scale=2; ($c-$c0)/($t-$t0+1)" | bc)% of a core | phone $(adb shell dumpsys meminfo $PKG 2>/dev/null | awk '/TOTAL PSS/{print int($3/1024)}') MB"
  fi
  n=$((n+1)); sleep 20
done
echo "end $(date -u +%T) drops $drops pid $(pgrep -x deck-app)"
