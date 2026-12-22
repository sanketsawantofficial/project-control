#!/bin/bash
# A person's first minutes with the phone app on a clean Android phone (an emulator on
# GitHub, walk.yml): install, open, read every screen through Android's own
# accessibility tree (what TalkBack reads), press each button it offers, turn the phone,
# leave and come back, then a few thousand random taps. Any crash or "isn't responding"
# is a problem. Pictures and the words on screen go to $2; results to $2/walk.txt.
# Usage: walk-phone.sh APP.apk OUT_DIR PACKAGE
set -u
export LC_ALL=C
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

# Every button the app offers, the way a curious person tries them: on each screen,
# press the first button not pressed before (a tap, or with hold: a long press); when
# the app is left, come back. $1 names the walk, $2 is "tap" or "hold".
explore() {
  local name=$1 how=$2 pressed="$out/pressed-$1.txt" waited=0 next words last
  : > "$pressed"
  for round in $(seq 1 30); do
    last=$(ls "$out"/*.xml | sort | tail -1)
    node "$(dirname "$0")/walk-phone-screen.mjs" "$last" > "$out/buttons-$name-$round.txt"
    next=""
    while IFS= read -r line; do
      words=${line#*| }
      grep -qxF "$words" "$pressed" && continue
      next=$line; break
    done < "$out/buttons-$name-$round.txt"
    if [ -z "$next" ]; then
      # A screen that is still busy (looking for the PC) gets a moment before giving up
      [ "$waited" = 1 ] && { note "Every button on this screen pressed once"; break; }
      waited=1; sleep 6; picture "$name-waited-$round"; continue
    fi
    waited=0
    words=${next#*| }; echo "$words" >> "$pressed"
    set -- ${next%% |*}
    if [ "$how" = hold ]; then
      adb shell input swipe "$1" "$2" "$1" "$2" 1200; sleep 2; note "Held: $words"
    else
      adb shell input tap "$1" "$2"; sleep 2; note "Pressed: $words"
    fi
    picture "$name-$round"
    crashed && open_app
    in_front || { note "Left the app; coming back"; adb shell input keyevent KEYCODE_BACK; sleep 1; in_front || open_app; picture "$name-back-$round"; }
  done
}
explore first-run tap

# The sample deck, from a fresh start: every key and tool tapped, then every one held
# (a long press must only show what a key does, never change it: production plan 5.28)
note "== The sample deck"
# From a fresh start to the sample deck; false when the first screen doesn't offer it
to_sample() {
  adb shell pm clear "$pkg" > /dev/null
  open_app; picture "sample-start-$1"
  sample=$(node "$(dirname "$0")/walk-phone-screen.mjs" "$(ls "$out"/*.xml | sort | tail -1)" | grep -m1 "| See a sample deck")
  [ -n "$sample" ] || { problem "No 'See a sample deck first' on the first screen"; return 1; }
  set -- ${sample%% |*}; adb shell input tap "$1" "$2"; sleep 3; picture "sample-deck-$1"
}
if to_sample tap; then explore sample-tap tap; fi
if to_sample hold; then explore sample-hold hold; fi

note "== Turn the phone on its side and back"
# Which way the screen really is: 0 upright, 1 on its side
facing() { adb shell dumpsys window displays | grep -m1 -o 'cur=[0-9]*x[0-9]*' | awk -F'[=x]' '{ print ($2 > $3) ? 1 : 0 }'; }
# Turns the phone, and checks that the screen really turned: setting user_rotation alone
# did nothing on this emulator, and upright pictures were called sideways
turn() {
  [ "$(facing)" = "$1" ] && return 0
  adb shell settings put system accelerometer_rotation 0
  adb shell settings put system user_rotation "$1"; sleep 3; [ "$(facing)" = "$1" ] && return 0
  adb shell wm set-user-rotation lock "$1" > /dev/null 2>&1; sleep 3; [ "$(facing)" = "$1" ] && return 0
  problem "The phone didn't turn (wanted $1, the screen says $(facing))"
  return 1
}
last_xml() { ls "$out"/*.xml | sort | tail -1; }
# Presses the button that starts with these words on the last picture's screen
press() {
  local at; at=$(node "$(dirname "$0")/walk-phone-screen.mjs" "$(last_xml)" | grep -m1 "| $1")
  [ -n "$at" ] || { problem "No '$1' to press"; return 1; }
  set -- ${at%% |*}; adb shell input tap "$1" "$2"; sleep 3
}
# Every one of these buttons is on the last picture's screen, not under its edge
in_sight() {
  local where=$1 words; shift
  for words in "$@"; do
    node "$(dirname "$0")/walk-phone-screen.mjs" "$(last_xml)" | grep -q "| $words" && note "In sight, $where: $words" || problem "$where: '$words' isn't in sight"
  done
}
adb shell pm clear "$pkg" > /dev/null
open_app; turn 1
picture sideways-welcome; crashed; in_sight "welcome on its side" "Get started" "See a sample deck"
press "Get started"; picture sideways-hand; in_sight "your hand on its side" "Continue" "Skip"
press "Continue"; picture sideways-pair; in_sight "pairing on its side" "Scan the QR code" "Pair without the camera" "Skip for now"
turn 0; picture upright-pair; crashed; in_sight "pairing upright" "Scan the QR code" "Pair without the camera" "Skip for now"
turn 1; picture sideways-pair-again; press "Pair without the camera"; sleep 12
picture sideways-no-pc; crashed; in_sight "No PC found on its side" "Look again" "Scan the QR code"
# The scanner follows the phone: held upright, it stays upright
turn 0; picture upright-no-pc
adb shell pm grant "$pkg" android.permission.CAMERA
if press "Scan the QR code"; then
  picture scanner-upright; crashed
  size=$(node -e 'const b=require("fs").readFileSync(process.argv[1]);console.log(b.readUInt32BE(16)<b.readUInt32BE(20)?"upright":"sideways")' "$(ls "$out"/*.png | sort | tail -1)")
  [ "$size" = upright ] && note "The scanner stays upright" || problem "The scanner turned itself on its side"
  adb shell input keyevent KEYCODE_BACK; sleep 2
fi
# Light: the clock and battery stay dark after a turn (look at the pictures)
adb shell cmd uimode night no; sleep 3; open_app; picture light-upright
turn 1; picture light-sideways; turn 0; picture light-upright-again; crashed && open_app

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
