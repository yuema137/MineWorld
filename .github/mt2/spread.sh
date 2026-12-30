#!/usr/bin/env bash
# planted faults for the shop signs and the shelf tests of the program; each must make a test fail. A test that does not end within its time or memory is a failed test.
set -uo pipefail
M=.github/mt2; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
if [ "$1" = signs ]; then T="--test shop_signs"; F="_"; else T="--bin mineworld"; F="shelf_tests"; fi
t() { echo "== $1"; cargo test --locked -q -p mineworld-cli $T --no-run 2>&1 | grep -E "^error" -A12 | head -30
  ( ulimit -v 9000000; timeout -k 5 900 cargo test --locked --no-fail-fast -p mineworld-cli $T -- $F 2>&1; echo "status $?" ) | grep -E "^test |^error|panicked|memory|^status" | cut -c1-200 | head -30; echo "== end $1"; }
plant() { cp "$2" /tmp/keep; python3 -I $M/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT $1"; t "planted: $1"; cp /tmp/keep "$2"; }
t "as it is"
S=systems/economy/src/shelf.rs; D=cognition/drive/src/shelf.rs; O=cognition/drive/src/door.rs; G=tools/cli/src/signs.rs
if [ "$1" = signs ]; then
plant "a true sign is not asked for" $G ".difference(&made)" ".difference(&said)"
plant "a missing time is not named" $G "made.difference(&said)" "made.difference(&made)"
plant "a meant wrong sign is refused" $G "untrue.retain(|each| !each.meant);" "untrue.retain(|_| true);"
plant "another shop's shift counts" $G "job.employer() == shop.operator() && " ""
else
plant "a new price is no look" $S "if now == shelf.on_sale {" "if now.len() == shelf.on_sale.len() {"
plant "nothing brings them back" $D "!since(observation, look.last_at, sign) && " ""
plant "they go back at once" $O "view.nothing_for_me.contains(&place) && " "false && "
fi
