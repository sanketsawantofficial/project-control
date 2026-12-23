export DISPLAY=:7 LC_ALL=C.UTF-8 CARGO_TERM_COLOR=never
B=feature/better-keys
O=$HOME/work/project-control/project-control
W=$HOME/work/project-control/app
Get() { [ -d $W/.git ] || { mkdir -p $W; git -C $W init -q; git -C $W remote add origin "$(git -C $O remote get-url origin)"; h=$(git -C $O config --includes --get-all http.https://github.com/.extraheader | head -1); [ -n "$h" ] && git -C $W config http.https://github.com/.extraheader "$h"; }; git -C $W fetch -q --depth 1 origin $B && git -C $W reset -q --hard FETCH_HEAD; git -C $W log -1 --format='%h %s'; }
Show() { awk '/^failures:$/{f=!f} /^---- /{p=1} /^failures:$/&&!f{p=0} p{print} /^test result: F|^error|could not compile|: error/{print; p=0} /^test result: ok/{n++} END{print n+0, "test files passed"}' | head -${1:-140}; }
