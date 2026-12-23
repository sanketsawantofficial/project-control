export ANDROID_HOME=${ANDROID_HOME:-/usr/local/lib/android/sdk}
export PATH=$PATH:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin
export DISPLAY=:7 LC_ALL=C.UTF-8
PKG=$(grep -oP 'APP_ID = "\K[^"]+' /home/runner/work/project-control/project-control/rel/product.toml)
S=0
P() { S=$((S+1)); adb exec-out screencap -p > $OUT/$STEP-$(printf %02d $S)-$1.png; echo "shot $STEP-$(printf %02d $S)-$1"; }
W() { adb shell rm -f /sdcard/u.xml; for i in 1 2 3; do adb shell uiautomator dump /sdcard/u.xml 2>&1 | grep -q dumped && break; done; adb pull /sdcard/u.xml /tmp/u.xml >/dev/null 2>&1; python3 -I /tmp/uw.py /tmp/u.xml; }
T() { l=$(W | grep -m${2:-1} -E "\| ($1)" | tail -1); [ -z "$l" ] && { echo "NOT FOUND $1"; return; }; xy=${l%% *}; adb shell input tap ${xy/,/ }; echo "tapped $1 $xy"; sleep ${3:-1.2}; }
cat > /tmp/uw.py <<'E'
import sys,re,xml.etree.ElementTree as E
for n in E.parse(sys.argv[1]).iter('node'):
    a=n.attrib;t=' / '.join(x for x in (a['text'],a['content-desc']) if x)
    if t or a['clickable']=='true':
        b=list(map(int,re.findall(r'\d+',a['bounds'])))
        print(f"{(b[0]+b[2])//2},{(b[1]+b[3])//2} {b[2]-b[0]}x{b[3]-b[1]}{' tap' if a['clickable']=='true' else ''}{' off' if a['enabled']=='false' else ''}{' [on]' if a['checked']=='true' else ''}{' sel' if a['selected']=='true' else ''} | {t}".replace('\n',' / '))
E
go() { adb shell am start -n $(adb shell cmd package resolve-activity --brief $PKG | tail -1) >/dev/null 2>&1; sleep ${1:-3}; }
export ANDROID_AVD_HOME=$HOME/.config/.android/avd
R=$HOME/work/project-control/project-control/hand11/lin
Obs() { node $R/obs.cjs "$@"; }
K() { xdotool search --name '^KreZ Control$' | head -1; }
KS() { S=$((S+1)); import -window root -crop ${2:-1280x800+0+0} +repage $OUT/$STEP-$(printf %02d $S)-$1.png; echo "pcshot $STEP-$(printf %02d $S)-$1"; }
C() { xdotool mousemove $1 $2; sleep .1; xdotool click ${3:-1}; sleep ${4:-.6}; }
QR() { # x y size on screen -> poster
 import -window root -crop $3x$3+$1+$2 +repage /tmp/q.png; convert -size 1000x1000 xc:white \( /tmp/q.png -filter point -resize 700x700 \) -geometry +150+20 -composite /tmp/p$RANDOM$RANDOM.png; f=$(ls -t /tmp/p[0-9]*.png | head -1); adb emu virtualscene-image wall $f; adb emu virtualscene-image table $f; python3 $R/pose.py -2.15 0.58 1.9 0 -150 0; }
# Connection tests: up = the phone is signed in to the PC; seconds until it is (or isn't)
up() { adb shell cat /proc/net/tcp /proc/net/tcp6 2>/dev/null | grep -qE ":224C 01 "; }
now() { date +%s.%N; }
till() { local t0=$(now) n=${2:-90}; while :; do if [ $1 = up ]; then up && break; elif [ $1 = down ]; then up || break; elif [ $1 = obs ]; then ss -Htn state established "dport = :4455" | grep -q . && break; fi; [ $(echo "$(now)-$t0>$n" | bc) = 1 ] && { echo "$1: not after $n s"; return 1; }; sleep .05; done; printf '%s after %.1f s\n' $1 $(echo "$(now)-$t0" | bc); }
O=$HOME/work/project-control/project-control
Take() { # branch file to -> a build made on another runner
 git -C $O fetch -q --depth 1 origin $1 && git -C $O show FETCH_HEAD:$2 > $3 && ls -la $3; }
New=/tmp/newpc/deck-app
Pc() { setsid nohup $New > /tmp/app.log 2>&1 < /dev/null & }
CK() { eval $(xdotool getwindowgeometry --shell $(K)); C $((X+$1)) $((Y+$2)) ${3:-1} ${4:-.6}; } # inside the PC app's window
Pair() { T "Look again|Pair without" 1 7; T "runner" 1 3; CK 795 516 1 4; }
