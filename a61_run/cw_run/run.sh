#!/usr/bin/env bash
# run.sh base|new MARGIN: seeds 1 to 20 of the town on drive, two days each, one row and one digest of facts per seed
set -uo pipefail
cp -r cw_run /tmp/cw_run; M=/tmp/cw_run; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
sudo apt-get install -y -q zstd >/dev/null 2>&1
if [ "$1" = base ]; then git checkout -q "$BASE" || exit 1; fi
echo "== $1 margin $2 tree $(git rev-parse HEAD)"
python3 $M/town.py; [ "$2" = 0 ] || python3 $M/margin.py "$2" || exit 1
python3 $M/seed.py; cat $M/measure.rs >> tools/cli/src/run/drive_tests.rs
cargo test --locked -q -p mineworld-cli --bin mineworld --no-run 2>&1 | grep -E "^error" -A14 | head -60
B=$(for f in $(ls -t target/debug/deps/mineworld-* | grep -v "\.d$"); do [ -x $f ] && $f --list 2>/dev/null | grep -q zz_measure && echo $PWD/$f && break; done)
[ -n "$B" ] || { echo "no binary"; exit 1; }; sha256sum $B
export B M ROOT=$PWD M_UNTIL=172800 M_TOWN=$PWD/t/market-town TAG="$1-$2"
one() { s=$1; (cd tools/cli && M_SEED=$s M_SAVE=$ROOT/t/s$s timeout 1500 $B zz_measure --nocapture > $ROOT/t/$s.log 2>&1) || { echo "RUN $s failed"; tail -5 t/$s.log; return; }
  python3 $M/unseal.py t/s$s t/u$s >/dev/null && python3 $M/count.py t/u$s $s 2 | sed "s/^ROW/ROW $TAG/"; python3 $M/digest.py t/u$s $s $TAG; rm -rf t/s$s t/u$s; }
export -f one; seq 1 20 | xargs -P 4 -I{} bash -c 'one {}' | tee rows.txt
[ "$(grep -c '^ROW' rows.txt)" = 20 ]
