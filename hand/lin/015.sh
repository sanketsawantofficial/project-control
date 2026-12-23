adb shell input tap 540 687; sleep 1; P samepage; W | sed -n 4,14p; Obs SetCurrentProgramScene '{"sceneName":"Gameplay"}' >/dev/null
adb shell input swipe 950 389 150 389 400; sleep 1.5; P row; W | sed -n 4,16p; T "Levels" 1 1.2; P levels; W | sed -n 4,30p; T "Stats" 1 1.2; P stats; T "Sounds" 1 1.2; P sounds; T "Scenes" 1 1.2; P scenes
