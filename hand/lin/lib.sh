export ANDROID_HOME=${ANDROID_HOME:-/usr/local/lib/android/sdk}
export PATH=$PATH:$ANDROID_HOME/platform-tools:$ANDROID_HOME/emulator:$ANDROID_HOME/cmdline-tools/latest/bin
export DISPLAY=:7 LC_ALL=C.UTF-8
PKG=$(grep -oP 'APP_ID = "\K[^"]+' /home/runner/work/project-control/project-control/product.toml)
S=0
