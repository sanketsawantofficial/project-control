# limit=200
# The app again from the newest code on the branch
(cd $R0 && git fetch -q --depth 1 origin feature/better-keys && git reset -q --hard FETCH_HEAD && git log -1 --format=%h; free -g | head -2)
