#!/bin/bash
# The link between a real Android phone (an emulator on its own Wi-Fi, link-walk.yml) and
# the real PC link: pair without the camera, press a key, then everything that breaks a
# connection at home, one after another. Each time the phone must come back by itself, a
# press must reach the PC, and the phone app must still be running. Beta.11's worst fault
# (the phone app closing for good once the PC's address changed) would have failed here.
# Usage: walk-link.sh APP.apk OUT_DIR PACKAGE STAND_IN_PC AVD
set -u
export LC_ALL=C.UTF-8
apk=$1; out=$2; pkg=$3; pc=$4; avd=$5
mkdir -p "$out"; said="$out/pc.txt"; : > "$said"
problems=0; shots=0
note() { echo "$1" | tee -a "$out/walk.txt"; }
problem() { problems=$((problems + 1)); note "PROBLEM: $1"; picture problem; }
picture() { shots=$((shots + 1)); adb exec-out screencap -p > "$out/$(printf %02d $shots)-$1.png"; }
now() { date +%s%N; }

# --- A home network: one cable the phone's Wi-Fi hangs on, with addresses given out. The
# router (.254) stays; the PC's own address (.1) can change. The PC is announced at both, and
# only its own answers: a PC on a cable and on Wi-Fi at once, with one of them out
lan() {
  sudo ip tuntap add dev tap0 mode tap user "$USER"
  sudo ip addr add 192.168.77.254/24 dev tap0
  sudo ip addr add 192.168.77.1/24 dev tap0
  sudo iptables -I INPUT -d 192.168.77.254 -p tcp --dport 8780 -j REJECT
  sudo ip link set tap0 up
  sudo sh -c 'echo 1 > /proc/sys/net/ipv4/ip_forward'
  sudo iptables -t nat -A POSTROUTING -s 192.168.77.0/24 ! -o tap0 -j MASQUERADE
  sudo iptables -I FORWARD -i tap0 -j ACCEPT
  sudo iptables -I FORWARD -o tap0 -j ACCEPT
  sudo setsid nohup dnsmasq -k --interface=tap0 --bind-dynamic --log-facility=- --log-dhcp \
    --dhcp-range=192.168.77.50,192.168.77.90,12h \
    --dhcp-option=3,192.168.77.254 --dhcp-option=6,192.168.77.254 > "$out/addresses.txt" 2>&1 < /dev/null &
}

# --- The PC: the real link, keeping its identity and phones in a folder
pc_start() {
  tail -f /dev/null | setsid "$pc" --folder "$out/pc" --port 8780 --announce "Walk PC" --yes --say >> "$said" 2>&1 &
  sleep 1; pc_id=$(pgrep -f -- '--announce Walk PC' | head -1)
}
pc_stop() { kill "$pc_id"; sleep 0.5; }

# --- The phone
words() {
  adb shell uiautomator dump /sdcard/ui.xml > /dev/null 2>&1
  adb exec-out cat /sdcard/ui.xml | python3 -I -c '
import re, sys, xml.etree.ElementTree as tree
for node in tree.fromstring(sys.stdin.read()).iter("node"):
    said = " / ".join(filter(None, (node.get("text"), node.get("content-desc"))))
    left, top, right, bottom = map(int, re.findall(r"\d+", node.get("bounds")))
    if said:
        print((left + right) // 2, (top + bottom) // 2, "|", said.replace("\n", " "))
' 2>/dev/null
}
# Tap the first thing whose words match; false when nothing does
tap() {
  local at; at=$(words | grep -m1 -E "\| ($1)") || return 1
  set -- $at; adb shell input tap "$1" "$2"
}
open_app() { adb shell monkey -p "$pkg" -c android.intent.category.LAUNCHER 1 > /dev/null 2>&1; }
running() { [ -n "$(adb shell pidof "$pkg")" ]; }

# Seconds until the PC says this word again, counted from $2; "" when it doesn't
after() {
  local word=$1 since=$2 most=$3 start; start=$(now)
  while [ $((($(now) - start) / 1000000000)) -lt "$most" ]; do
    if [ "$(grep -c "^$word" "$said")" -gt "$since" ]; then
      echo $((($(now) - start) / 1000000)); return
    fi
    sleep 0.1
  done
}
count() { grep -c "^$1" "$said"; }

# A press on the deck reaches the PC
press() {
  local before ms; before=$(count "press k1")
  tap "Gameplay" || { problem "$1: no Gameplay key on screen"; return; }
  ms=$(after "press k1" "$before" 6)
  [ -n "$ms" ] && note "  a press reached the PC" || problem "$1: a press never reached the PC"
}

# $1 what happens, $2 the seconds it may take, $3 breaks it, $4 mends it. A short gap can
# leave the link standing: then a press that works says so
comes_back() {
  note "== $1"
  local before pressed ms; before=$(count connected); pressed=$(count "press k1")
  eval "$3"; picture "$(echo "$1" | tr -cs 'A-Za-z0-9' '-')"
  eval "$4"
  ms=$(after connected "$before" "$2")
  running || problem "$1: the phone app closed"
  if [ -n "$ms" ]; then
    note "  back in $((ms / 1000)).$((ms % 1000 / 100)) s"; sleep 2; press "$1"
  elif tap "Gameplay" && [ -n "$(after "press k1" "$pressed" 6)" ]; then
    note "  the link held, and a press reached the PC"
  else
    problem "$1: not back after $2 s"
  fi
}

lan
echo no | avdmanager create avd -n "$avd" -k "system-images;android-34;google_apis;x86_64" -d pixel_5 --force > /dev/null 2>&1
setsid nohup emulator -avd "$avd" -no-window -gpu swangle_indirect -no-snapshot -no-boot-anim -no-audio \
  -no-metrics -feature -WiFiPacketStream -wifi-tap tap0 > "$out/emulator.txt" 2>&1 < /dev/null &
for _ in $(seq 100); do
  [ "$(adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r')" = 1 ] && break; sleep 3
done
for try in $(seq 20); do
  adb shell ping -c1 -W2 192.168.77.1 > /dev/null 2>&1 && break
  [ "$try" = 20 ] && { adb shell ip addr > "$out/phone-network.txt"; problem "The phone isn't on the test's Wi-Fi"; }
  sleep 2
done
adb shell svc data disable  # The phone's own Wi-Fi only: the runner answers on mobile data too
for size in window transition; do adb shell settings put global ${size}_animation_scale 0; done

note "== Pair without the camera"
pc_start
adb install -r "$apk" > "$out/install.txt" 2>&1 || problem "Install failed"
adb logcat -c -b crash; open_app
start=$(now)
while [ "$(count paired)" = 0 ] && [ $((($(now) - start) / 1000000000)) -lt 120 ]; do
  # Picked: a moment for the PC's answer, or a second tap would start it over
  tap "Walk PC" && { after paired 0 15 > /dev/null; continue; }
  tap "Pair without" || tap "Continue" || tap "Get started" || tap "Look again"
  sleep 2
done
[ "$(count paired)" = 0 ] && { words > "$out/not-paired.txt"; problem "Not paired after two minutes"; note "$problems problems"; exit 1; }
note "  paired"; sleep 4
# The first deck may come with a tip or two over it
for _ in 1 2 3; do words | grep -q "Gameplay" && break; tap "Not now|Skip|Got it|Done|Open my deck|Close" ; sleep 2; done
picture deck; press "The first press"

comes_back "The Wi-Fi off for 12 seconds" 25 \
  'adb shell svc wifi disable; sleep 12' 'adb shell svc wifi enable'
comes_back "The Wi-Fi off for 2 seconds" 12 \
  'adb shell svc wifi disable; sleep 2' 'adb shell svc wifi enable'
comes_back "The PC app closed and opened again" 25 'pc_stop; sleep 15' 'pc_start'
comes_back "The PC asleep for 50 seconds" 25 'kill -STOP "$pc_id"; sleep 50' 'kill -CONT "$pc_id"'
comes_back "The PC gets a new address" 60 \
  'pc_stop; sudo ip addr add 192.168.77.2/24 dev tap0; sudo ip addr del 192.168.77.1/24 dev tap0; sleep 3' \
  'pc_start'
comes_back "The PC gets a newer kind of address too (IPv6)" 25 \
  'pc_stop; sudo ip -6 addr add fd77::1/64 dev tap0; sleep 3' 'pc_start'
comes_back "The phone app closed and opened again" 15 \
  'adb shell am force-stop "$pkg"; sleep 2' 'open_app'
comes_back "The phone locked for a minute" 25 \
  'adb shell input keyevent KEYCODE_SLEEP; sleep 60' \
  'adb shell input keyevent KEYCODE_WAKEUP; adb shell wm dismiss-keyguard; open_app'

note "== Ten minutes on the deck"
gone=$(count gone); before=$(count "press k1")
for _ in $(seq 20); do tap "Gameplay" || true; sleep 28; done
note "  $(($(count "press k1") - before)) of 20 presses reached the PC, $(($(count gone) - gone)) drops"
[ "$(($(count "press k1") - before))" = 20 ] || problem "A press was lost"
[ "$(count gone)" = "$gone" ] || problem "The phone dropped out by itself"

if adb logcat -d -b crash | grep -q "$pkg"; then
  adb logcat -d -b crash > "$out/crash.txt"; problem "The phone app crashed (crash.txt)"
fi
note "$problems problems"
[ "$problems" = 0 ]
