#!/usr/bin/env bash
# spread.sh before|after FIRST LAST: free runs of the town on drive, three days each
set -uo pipefail
M=.github/mt2; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0; echo "== tree $(git rev-parse HEAD) arm $1 seeds $2 $3"
sudo apt-get install -y -q zstd >/dev/null 2>&1
if [ "$1" = test ]; then
  cargo fmt --all --check && echo "== fmt ok"
  cargo clippy --locked -q -p mineworld-drive --all-targets -- -D warnings 2>&1 | tail -30; echo "== clippy ${PIPESTATUS[0]}"
  t() { echo "== $1"; cargo test --locked -p mineworld-drive 2>&1 | grep -E "^test .*FAILED|^test result|^error|panicked" -A3 | cut -c1-200; }
  t "as it is"
  plant() { cp "$2" /tmp/keep; python3 -I $M/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT"; t "planted: $1"; cp /tmp/keep "$2"; }
  C=cognition/drive/src/choice.rs
  plant "the order turned" $C "        .max()?;\n    offered(act" "        .min()?;\n    offered(act"
  plant "only buy is ordered" $C "Entry::PickUp | Entry::Buy => most_filling(entry.act(), seed, me, view)," "Entry::Buy => most_filling(entry.act(), seed, me, view),\n        Entry::PickUp => offered(entry.act(), seed, me, view, |item| item.is_some_and(|item| view.nourishing.contains_key(&item))),"
  plant "eating is not ordered" $C "            most_filling(act, seed, me, view)\n" "            offered(act, seed, me, view, |item| item.is_some_and(|item| view.nourishing.contains_key(&item)))\n"
  plant "what is refused counts too" cognition/drive/src/view.rs "        .filter(|offer| offer.is_available())\n        .map(|offer| Offered {" "        .map(|offer| Offered {"
  exit 0
fi
[ "$1" = before ] && { git checkout -q "$(cat $M/base)" -- cognition/drive/src || exit 1; echo "== drive of $(cat $M/base)"; }
python3 $M/town.py || exit 1; python3 $M/seed.py; cat $M/measure.rs >> tools/cli/src/run/drive_tests.rs
cargo test --locked -q -p mineworld-cli --bin mineworld --no-run 2>&1 | grep -E "^error" -A14 | head -60
B=$(for f in $(ls -t target/debug/deps/mineworld-* | grep -v "\.d$"); do [ -x $f ] && $f --list 2>/dev/null | grep -q zz_measure && echo $PWD/$f && break; done); echo "== binary $B"; [ -n "$B" ] || exit 1
export B M ROOT=$PWD M_UNTIL=259200 M_TOWN=$PWD/t/market-town
one() { s=$1; (cd tools/cli && M_SEED=$s M_SAVE=$ROOT/t/s$s timeout 2400 $B zz_measure --nocapture > $ROOT/t/$s.log 2>&1) || { echo "RUN $s failed"; tail -5 t/$s.log; return; }
  python3 $M/unseal.py t/s$s t/u$s >/dev/null && python3 $M/count.py t/u$s $s 3; rm -rf t/s$s t/u$s; }
export -f one; seq $2 $3 | xargs -P 4 -I{} bash -c 'one {}'; date
