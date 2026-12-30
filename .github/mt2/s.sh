#!/usr/bin/env bash
set -uo pipefail
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
t() { echo "== test $*"; cargo test --locked --no-fail-fast "$@" 2>&1 | grep -E "^test .*FAILED|^test result: F|^error|panicked|left:|right:" -A5 | cut -c1-400 | head -260; echo "== ended ${PIPESTATUS[0]} $*"; }
case $1 in
clippy) cargo fmt --all --check && echo "== fmt ok"
  cargo clippy --locked -q --workspace --all-targets -- -D warnings 2>&1 | tail -150; echo "== clippy ${PIPESTATUS[0]}"
  cargo run --locked -q -p mineworld-cli --bin mineworld -- reference --out docs/reference 2>&1 | tail -3; echo "PATCH-BEGIN"; git diff docs/reference | base64 -w 200; echo "PATCH-END";;
small) t -p mineworld-economy; t -p mineworld-recollection; t -p mineworld-decision; t -p mineworld-drive;;
installed) t -p mineworld-installed-systems; t -p mineworld-installed-models; t -p mineworld-messages; t -p mineworld-price-survey; t -p mineworld-worldpack;;
dbg) t -p mineworld-cli --bin mineworld shelf_tests; t -p mineworld-recollection;;
cli) t -p mineworld-cli --bin mineworld; t -p mineworld-cli --test shop_signs --test shop_hours;;
esac
