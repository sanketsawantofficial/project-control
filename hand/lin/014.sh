# limit=300
T "I'm quiet on purpose" 1 1; Obs StopStream '{}' ToggleInputMute '{"inputName":"Mic/Aux"}' >/dev/null; sleep 3; P off; W | grep -i allow; T 'Allow$' 1 1.5
T "Scenes" 1 1; P medium; T "Settings" 1 1.5; T "Large" 1 1; adb shell input keyevent BACK; sleep 1; P large; T "Settings" 1 1; T "Medium" 1 1; adb shell input keyevent BACK; sleep 1
adb shell settings put system font_scale 2.0; sleep 3; P font2; T "Controls" 1 1.5; P font2c; adb shell settings put system font_scale 1.0; sleep 2; P controls; T "Pause recording" 1 1.5; P pausenorec; T "Recording on" 1 3; P rec; T "Pause recording" 1 2; P pause; sleep 1; Obs GetRecordStatus '{}'; W | sed -n 1,8p; KS pcpause; T "Recording on" 1 2
T "Studio Mode" 1 1.5; P studio; T "Studio Mode" 1 1
