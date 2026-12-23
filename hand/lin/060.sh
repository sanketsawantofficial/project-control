# limit=420
f=$(find / -name "KreZ-Control-android-1.0.0-beta.10.apk" 2>/dev/null | head -1); [ -z "$f" ] && { f=/tmp/a.apk; curl -sL -o $f https://github.com/sanketsawantofficial/project-control/releases/download/v1.0.0-beta.10/KreZ-Control-android-1.0.0-beta.10.apk; }; ls -l $f; adb install -r $f 2>&1 | tail -1; s=$(date +%s%N); go 5; P first; W | head -30
