# limit=290
Take walk-results/web phone-new.apk /tmp/phone-new.apk; adb install -r /tmp/phone-new.apk 2>&1 | tail -1; go 6; P first; adb shell am force-stop $PKG; sleep 1
adb shell screenrecord --time-limit 5 --bit-rate 8000000 /sdcard/r.mp4 & sleep 1; adb shell am start -W -n $(adb shell cmd package resolve-activity --brief $PKG | tail -1) | grep -E "Time|State"; wait; adb pull /sdcard/r.mp4 /tmp/r.mp4 >/dev/null
which ffmpeg >/dev/null && { ffmpeg -loglevel error -y -i /tmp/r.mp4 -vf "fps=5,scale=300:-1,tile=12x2" -frames:v 1 $OUT/$STEP-98-open.png; echo sheet; }
adb shell am force-stop $PKG; pkill -STOP -x deck-app; go 2.5; P pcfrozen; pkill -CONT -x deck-app; sleep 5; P back
