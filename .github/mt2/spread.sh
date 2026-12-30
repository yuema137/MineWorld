#!/usr/bin/env bash
# spread.sh on|off|nocafe : the acceptance runs of the remembered shelves, seven cases, seeds 7, 8, 9, two days
set -uo pipefail
M=.github/mt2; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0; echo "== tree $(git rev-parse HEAD) $1"
sudo apt-get install -y -q zstd >/dev/null 2>&1
python3 $M/patch.py || exit 1
cargo build --locked -q -p mineworld-cli --bin mineworld 2>&1 | grep -E "^error" -A14 | head -60; [ -x target/debug/mineworld ] || exit 1
export M; [ "$1" = off ] && export SW=off || export SW=on; [ "$1" = nocafe ] && export CO=nocafe || export CO=cafe
one() { c=$1; s=$2; t=t/$c-$s; python3 $M/town.py $t $c $SW $CO || return
  [ $SW = on ] && { target/debug/mineworld validate $t/market-town > $t.v 2>&1 || { [ $c = plain ] && { echo "VALIDATE $c"; cat $t.v; }; }; }
  timeout 3000 target/debug/mineworld run $t/market-town --headless --seed $s --days 2 --save $t/save > $t.log 2>&1 || { echo "RUN $c $s failed"; tail -5 $t.log; return; }
  grep -E "^walks|^no food|^sign" $t.log | sed "s/^/$c $s /" | cut -c1-200
  python3 $M/unseal.py $t/save $t/u >/dev/null && python3 $M/check.py $t/u $t.log $c $SW $CO $s 2; mkdir -p /tmp/saves/$c-$s; cp $t/u/world.sqlite $t.log /tmp/saves/$c-$s/; rm -rf $t; }
export -f one; mkdir -p t
printf "%s\n" "plain 8" "cafeout 9" "sold 8" | xargs -P 4 -L1 bash -c 'one $0 $1'; date
