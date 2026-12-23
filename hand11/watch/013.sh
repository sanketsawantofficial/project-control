# limit=1500
Get; cd $N
yes | "$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager" "platforms;android-37.0" "build-tools;37.0.0" > /dev/null
ls /usr/lib/jvm; export JAVA_HOME=$(ls -d /usr/lib/jvm/temurin-21* | head -1); echo $JAVA_HOME
[ -d /tmp/gradle-9.9.1 ] || { curl -sSL -o /tmp/g.zip https://services.gradle.org/distributions/gradle-9.9.1-bin.zip && unzip -q /tmp/g.zip -d /tmp; }
(time /tmp/gradle-9.9.1/bin/gradle -p phone :androidApp:assembleRelease -q) 2>&1 | tail -15; f=$(ls phone/androidApp/build/outputs/apk/release/*.apk | head -1); ls -la $f; cp $f $OUT/phone-new.apk; cp $f /tmp/new/phone-new.apk
