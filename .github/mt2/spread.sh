#!/usr/bin/env bash
# planted faults for the remembered shelves; each must make a test fail
set -uo pipefail
M=.github/mt2; export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
if [ "$1" = a ]; then T="-p mineworld-economy -p mineworld-recollection -p mineworld-drive"; else T="-p mineworld-cli --bin mineworld"; F="shelf_tests signs outlook"; fi
t() { echo "== $1"; if [ -n "${F:-}" ]; then for f in $F; do cargo test --locked --no-fail-fast $T -- $f 2>&1; done; else cargo test --locked --no-fail-fast $T 2>&1; fi | grep -E "^test .*FAILED|^error|panicked| --- FAILED" | cut -c1-200 | head -14; echo "== end $1"; }
plant() { cp "$2" /tmp/keep; python3 -I $M/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT $1"; t "planted: $1"; cp /tmp/keep "$2"; }
t "as it is"
S=systems/economy/src/shelf.rs; D=cognition/drive/src/shelf.rs; O=cognition/drive/src/door.rs; C=cognition/drive/src/choice.rs
if [ "$1" = a ]; then
plant "a closed shop shows its shelf" $S "if !shop.open_at(world.at()) || !living_person" "if !living_person"
plant "each thing laid out is a look" $S "if shelf.laid_out {" "if true {"
plant "every sale is a look" $S "if now == shelf.on_sale {" "if false {"
plant "goods times wake nobody" $S "[next_opening(shop, after), shop.next_goods(after)]" "[next_opening(shop, after), None]"
plant "openings wake nobody" $S "[next_opening(shop, after), shop.next_goods(after)]" "[None, shop.next_goods(after)]"
plant "a keeper sees their own goods" $S "let for_me: &[OnSale] = if shop.kept_by(person) {" "let for_me: &[OnSale] = if false {"
plant "how many kinds is in the code" $S "for_me.len().min(usize::from(shelf.kinds.get()))" "for_me.len().min(32)"
plant "a silent shop is taken" $S "always_open && shop.sign()" "false && always_open && shop.sign()"
plant "rows of an older look count" $D "row.cites[1] == look.cites[1]" "true"
plant "a look that is not whole counts" $D "whole && !since" "!since"
plant "nothing brings them back" $D "!since(observation, look.last_at, sign) && " ""
plant "the purse is not asked" $D "is_some_and(|price| price <= purse)" "is_some()"
plant "food is not asked" $D "kind.is_some_and(&nourishes)" "kind.is_some()"
plant "every list turns away" $O " && list.contains(&Entry::Buy)" ""
plant "an interval that joins another opens" $D ".filter(|from| self.hours.iter().all(|other| other.until != *from))" ""
plant "an eater has nowhere to turn" $C "acts && !holding && " "acts && "
else
plant "a true sign is not asked for" tools/cli/src/signs.rs ".difference(&made)" ".difference(&said)"
plant "a missing time is not named" tools/cli/src/signs.rs "made.difference(&said)" "made.difference(&made)"
plant "they go back at once" $O "view.nothing_for_me.contains(&place) && " "false && "
plant "nothing brings them back" $D "!since(observation, look.last_at, sign) && " ""
plant "a new price is no look" $S "if now == shelf.on_sale {" "if now.len() == shelf.on_sale.len() {"
fi
