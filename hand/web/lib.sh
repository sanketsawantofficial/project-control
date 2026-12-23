export NODE_PATH=/tmp/pw/node_modules
SITE=https://krez-control.netlify.app
web() { cat /tmp/outweb/../weblib.js 2>/dev/null >/dev/null; cat > /tmp/w-$STEP.js; node /tmp/w-$STEP.js; }
