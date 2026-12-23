# limit=500
for t in Preview Plan Levels Stats Focus; do for i in 1 2 3; do l=$(W | grep -m1 -E "tap \| $t|sel \| $t"); [ -n "$l" ] && break; adb shell input swipe 900 384 300 384 250; sleep .7; done; xy=${l%% *}; echo "== $t $xy"; adb shell input tap ${xy/,/ }; sleep 1.5; P $t; W | sed -n '6,60p' | grep -v "tap | $"; done
