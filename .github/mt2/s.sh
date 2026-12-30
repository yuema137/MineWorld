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
dbg) python3 - <<'P'
p="tools/cli/src/run/shelf_tests.rs"; t=open(p).read()
a="        let came = mine(\"arrived\", \"person\");"
assert t.count(a)==1
t=t.replace(a,"""        for f in history { let m=(f.at().seconds()-genesis+BEGINS)/MINUTE; if m<760 { let mut s=String::from_utf8_lossy(f.payload().payload()).into_owned(); s.truncate(230); eprintln!("DBG {m} {} {s}", f.event_type().as_str()); } }
"""+a)
open(p,"w").write(t)
P
  cargo test --locked -p mineworld-cli --bin mineworld shelf_tests 2>&1 | grep -E "DBG|test |panicked|left|right|error" | cut -c1-330 | head -900;;
cli) t -p mineworld-cli --bin mineworld; t -p mineworld-cli --test shop_signs --test shop_hours;;
esac
