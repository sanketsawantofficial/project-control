# limit=290
Sc() { Obs GetCurrentProgramScene | grep -o '"currentProgramSceneName":"[^"]*"' | head -1; }
till down 60; Sc
t0=$(now); adb shell input tap 394 900; for i in $(seq 60); do s=$(Sc); [[ $s == *Gameplay* ]] && break; done; echo "$s after $(echo "$(now)-$t0" | bc)"; sleep 1; P key; W | sed -n 3,10p; till down 60; echo closed
t0=$(now); adb shell input tap 791 809; for i in $(seq 60); do s=$(Obs GetInputMute '{"inputName":"Mic/Aux"}'); [[ $s == *true* ]] && break; done; echo "$s after $(echo "$(now)-$t0" | bc)"; sleep 1.5; P mute; W | sed -n 9,12p
