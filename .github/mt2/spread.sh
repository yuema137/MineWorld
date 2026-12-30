#!/usr/bin/env bash
# two towns of the free hunger runs, each with and without the remembered shelves, fourteen days, everybody on `drive`
set -uo pipefail
M=.github/mt2; export M CARGO_INCREMENTAL=0; echo "== tree $(git rev-parse HEAD)"; mkdir -p out t
sudo apt-get install -y -q zstd >/dev/null 2>&1
cargo build --release --locked -q -p mineworld-cli --bin mineworld 2>&1 | grep -E "^error" -A14 | head -60; [ -x target/release/mineworld ] || exit 1
one() { k=$1; a=$2; n=$k-s101-$a; d=t/$n; mkdir -p $d; cp -r free-hunger/worlds/$k/mt1-mt $d/
  [ $a = on ] && { python3 $M/shelves.py $d/mt1-mt || return; }
  target/release/mineworld validate $d/mt1-mt --packs entities > out/$n.validate.txt 2>&1 || { echo "VALIDATE $n FAIL"; tail -5 out/$n.validate.txt; }
  target/release/mineworld run $d/mt1-mt --packs entities --headless --seed 101 --days 14 --decisions free-hunger/drive.yaml --save $d/save > out/$n.txt 2>&1; echo "RUN $n status $?"
  grep -q '(11 drive)' out/$n.txt || echo "RUN $n FAIL: not everybody on drive"
  grep -E "^day 14|^walks|^no food|^wall" out/$n.txt | cut -c1-900 | sed "s/^/$n /"
  python3 $M/storm.py $d/save $n; rm -rf $d; }
export -f one
for a in off on; do for k in e0-l140 e300-l140; do echo $k $a; done; done | xargs -P 4 -L1 bash -c 'one $0 $1'; echo "== end"
