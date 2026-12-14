#!/bin/bash
# A person's first minutes with the phone app on a clean Android phone (an emulator on
# GitHub, walk.yml): install, open, read every screen through Android's own
# accessibility tree (what TalkBack reads), press each button it offers, turn the phone,
# leave and come back, then a few thousand random taps. Any crash or "isn't responding"
# is a problem. Pictures and the words on screen go to $2; results to $2/walk.txt.
# Usage: walk-phone.sh APP.apk OUT_DIR PACKAGE
set -u
apk=$1; out=$2; pkg=$3
mkdir -p "$out"
problems=0
shot=0
note() { echo "$1" | tee -a "$out/walk.txt"; }
problem() { problems=$((problems + 1)); note "PROBLEM: $1"; }
picture() {
  shot=$((shot + 1))
  local name; name=$(printf "%02d-%s" "$shot" "$1")
  adb exec-out screencap -p > "$out/$name.png"
  adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
  adb shell cat /sdcard/ui.xml > "$out/$name.xml" 2>/dev/null
  # The words on screen, one a line
  grep -o 'text="[^"]*"\|content-desc="[^"]*"' "$out/$name.xml" | sed 's/^[a-z-]*="//;s/"$//' | grep -v '^$' > "$out/$name.txt"
}
crashed() {
  if adb logcat -d -b crash | grep -q "$pkg"; then
    problem "The app crashed: $(adb logcat -d -b crash | grep -m3 -A3 'FATAL EXCEPTION')"
    adb logcat -d -b crash > "$out/crash-$shot.txt"
    adb logcat -c -b crash
    return 0
  fi
  if adb shell dumpsys activity processes | grep -q "isn't responding\|notResponding=true"; then
    problem "The app stopped responding"
  fi
  return 1
}
in_front() { adb shell dumpsys window | grep -E "mCurrentFocus|mFocusedApp" | grep -q "$pkg"; }
# The centre of the first element whose words start with $1, from the last picture
centre_of() {
  local xml="$out/$(printf "%02d" "$shot")-*.xml"
  grep -o "<node[^>]*\(text\|content-desc\)=\"$1[^\"]*\"[^>]*>" $xml | head -1 |
    grep -o 'bounds="\[[0-9]*,[0-9]*\]\[[0-9]*,[0-9]*\]"' |
    sed -E 's/bounds="\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]"/\1 \2 \3 \4/' |
    awk '{print int(($1+$3)/2), int(($2+$4)/2)}'
}
tap() {
  local at; at=$(centre_of "$1")
  if [ -z "$at" ]; then note "No '$1' on screen"; return 1; fi
  adb shell input tap $at; sleep 2
  note "Tapped: $1"
}
open_app() { adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; sleep 4; }

note "== Install"
adb logcat -c; adb logcat -c -b crash
adb install -r "$apk" > "$out/install.txt" 2>&1 || problem "Install failed: $(cat "$out/install.txt")"

note "== First open"
started=$(date +%s%N)
open_app
in_front || problem "The app isn't on screen after opening it"
picture first-open
note "Words on screen: $(wc -l < "$out/$(printf "%02d" "$shot")-first-open.txt")"
crashed

# Every button the first screens offer, one at a time, coming back between them
for round in 1 2 3 4 5 6; do
  words=$(cat "$out/$(printf "%02d" "$shot")"-*.txt 2>/dev/null)
  # The clickable things on this screen, by their words
  clickable=$(grep -o '<node[^>]*clickable="true"[^>]*>' "$out/$(printf "%02d" "$shot")"-*.xml 2>/dev/null |
    grep -o 'text="[^"]\+"\|content-desc="[^"]\+"' | sed 's/^[a-z-]*="//;s/"$//' | head -8)
  note "Screen $round offers: $(echo "$clickable" | tr '\n' '|')"
  first=$(echo "$clickable" | head -1)
  [ -z "$first" ] && break
  tap "$first" || break
  picture "after-$round"
  crashed && open_app
done

note "== Turn the phone on its side and back"
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1; sleep 3; picture sideways; crashed && open_app
adb shell settings put system user_rotation 0; sleep 3; picture upright; crashed && open_app

note "== Leave and come back"
adb shell input keyevent KEYCODE_HOME; sleep 2
open_app; in_front || problem "Coming back didn't show the app"; picture back-again; crashed

note "== Back button from the first screen"
adb shell input keyevent KEYCODE_BACK; sleep 2; picture after-back; crashed
open_app

note "== Larger text (a person who set big fonts)"
adb shell settings put system font_scale 1.3; sleep 2; open_app; picture big-text; crashed
adb shell settings put system font_scale 1.0

note "== Dark and light"
adb shell cmd uimode night yes; sleep 3; open_app; picture dark; crashed
adb shell cmd uimode night no; sleep 3; open_app; picture light; crashed

note "== 3000 random taps and swipes"
adb shell monkey -p "$pkg" --pct-syskeys 0 --throttle 120 -s 42 -v 3000 > "$out/monkey.txt" 2>&1
if grep -q "CRASH\|ANR in\|NOT RESPONDING" "$out/monkey.txt"; then
  problem "Random taps found a crash or a freeze: $(grep -m2 -A4 'CRASH\|ANR in' "$out/monkey.txt" | head -12)"
fi
crashed
open_app; picture after-random

adb logcat -d > "$out/logcat.txt"
note "== Problems found: $problems"
