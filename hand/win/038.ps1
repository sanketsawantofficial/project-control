PShot s; & $adb logcat -d -t 400 | sls -i "zxing|krez|camera.*(error|fail)" | select -last 15; & $adb shell dumpsys media.camera | sls "preview-size:|picture-size:" | select -first 4
