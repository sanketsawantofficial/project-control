#!/bin/bash
# Runs each new step hand/lin/NNN.sh once and pushes what it made
set -u
in=$PWD; out=/tmp/out; mkdir -p $out; export OUT=$out
git -C $out init -q -b walk-results/phone
git -C $out remote add origin "$(git remote get-url origin)"
h=$(git config --includes --get-all http.https://github.com/.extraheader | head -1); [ -n "$h" ] && git -C $out config http.https://github.com/.extraheader "$h"
git -C $out config user.name walk; git -C $out config user.email walk@users.noreply.github.com
force=-f
push() { git -C $out add -A; git -C $out commit -qm "$1" --allow-empty; git -C $out push -q $force origin HEAD:walk-results/phone && force=; }
echo ready > $out/ready.txt; push ready
declare -A did; SECONDS=0
while [ $SECONDS -lt 20100 ]; do
  git fetch -q --depth 1 origin test/hand-beta10 2>/dev/null && git reset -q --hard FETCH_HEAD
  [ -e hand/lin/stop ] && break
  for f in $(ls hand/lin/*.sh | sort); do
    n=$(basename $f .sh); [ "$n" = lib ] && continue; [ -n "${did[$n]:-}" ] && continue; did[$n]=1
    cp $f /tmp/step.sh; cp hand/lin/lib.sh /tmp/lib.sh
    limit=$(head -1 $f | grep -oP 'limit=\K\d+' || echo 240)
    STEP=$n timeout $limit bash -c '. /tmp/lib.sh; . /tmp/step.sh' > $out/$n.txt 2>&1 < /dev/null || echo "exit $?" >> $out/$n.txt
    echo done > $out/$n.done; push "step $n"
  done
  sleep 2
done
exit 0
