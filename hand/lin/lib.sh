export ANDROID_HOME=${ANDROID_HOME:-/usr/local/lib/android/sdk}
export PATH=$PATH:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin
export DISPLAY=:7 LC_ALL=C.UTF-8
PKG=$(grep -oP 'APP_ID = "\K[^"]+' /home/runner/work/project-control/project-control/product.toml)
S=0
P() { S=$((S+1)); adb exec-out screencap -p > $OUT/$STEP-$(printf %02d $S)-$1.png; echo "shot $STEP-$(printf %02d $S)-$1"; }
W() { adb shell rm -f /sdcard/u.xml; for i in 1 2 3; do adb shell uiautomator dump /sdcard/u.xml 2>&1 | grep -q dumped && break; done; adb pull /sdcard/u.xml /tmp/u.xml >/dev/null 2>&1; python3 -I /tmp/uw.py /tmp/u.xml; }
T() { l=$(W | grep -m${2:-1} -E "\| $1" | tail -1); [ -z "$l" ] && { echo "NOT FOUND $1"; return; }; xy=${l%% *}; adb shell input tap ${xy/,/ }; echo "tapped $1 $xy"; sleep ${3:-1.2}; }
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
