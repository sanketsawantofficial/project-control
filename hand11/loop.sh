#!/bin/bash
# Runs each new step hand11/$1/NNN.sh once and pushes what it made to branch $2
set -u
which=$1; to=$2
in=$PWD; out=/tmp/out; mkdir -p $out; export OUT=$out HANDDIR=$in/hand11/$which
git -C $out init -q -b $to
git -C $out remote add origin "$(git remote get-url origin)"
h=$(git config --includes --get-all http.https://github.com/.extraheader | head -1); [ -n "$h" ] && git -C $out config http.https://github.com/.extraheader "$h"
git -C $out config user.name walk; git -C $out config user.email walk@users.noreply.github.com
force=-f
push() { git -C $out add -A; git -C $out commit -qm "$1" --allow-empty; git -C $out push -q $force origin HEAD:$to && force=; }
echo ready > $out/ready.txt; push ready
declare -A did; SECONDS=0
while [ $SECONDS -lt 20400 ]; do
  git fetch -q --depth 1 origin test/hand-beta10 2>/dev/null && git reset -q --hard FETCH_HEAD
  [ -e hand11/$which/stop ] && break
  for f in $(ls hand11/$which/[0-9]*.sh 2>/dev/null | sort); do
    n=$(basename $f .sh); [ -n "${did[$n]:-}" ] && continue; did[$n]=1
    cp $f /tmp/step.sh; cp hand11/$which/lib.sh /tmp/lib.sh
    limit=$(head -1 $f | grep -oP 'limit=\K\d+' || echo 240)
    STEP=$n timeout $limit bash -c '. /tmp/lib.sh; . /tmp/step.sh' > $out/$n.txt 2>&1 < /dev/null || echo "exit $?" >> $out/$n.txt
    echo done > $out/$n.done; push "step $n"
  done
  sleep 2
done
exit 0
