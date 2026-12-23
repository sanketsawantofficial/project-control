# limit=900
Get; cd $N; export JAVA_HOME=$(ls -d /usr/lib/jvm/temurin-21* | head -1)
(time /tmp/gradle-9.9.1/bin/gradle -p phone :androidApp:assembleRelease :wearApp:assembleDebug -q) 2>&1 | tail -25; f=$(ls phone/androidApp/build/outputs/apk/release/*.apk | head -1); ls -la $f; cp $f $OUT/phone-new.apk; cp phone/wearApp/build/outputs/apk/debug/*.apk $OUT/wear-new.apk; git log -1 --format=%h > $OUT/phone-new.txt
