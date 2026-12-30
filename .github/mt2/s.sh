#!/usr/bin/env bash
# every shipped world on main and on this branch: the parity record of each, and every line that differs
set -uo pipefail
BASE=a003fc3d0; export CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/tmp/tgt; mkdir -p /tmp/rec; git config advice.detachedHead false
H=$(git rev-parse HEAD^); git worktree add -q --detach /tmp/base $BASE; git worktree add -q --detach /tmp/head "$H"
for w in base head; do cd /tmp/$w; cargo build --release --locked -q -p mineworld-cli --bin mineworld || exit 1; cp /tmp/tgt/release/mineworld /tmp/mw-$w
  python3 scripts/ci_parity.py record --binary /tmp/mw-$w --out /tmp/rec/$w.txt 2>&1 | tail -3; echo "== $w $(git rev-parse --short HEAD) $(grep -c . /tmp/rec/$w.txt) lines"; done
python3 scripts/ci_parity.py diff /tmp/rec/base.txt /tmp/rec/head.txt | cut -c1-300 | head -60
echo "== lines that differ: $(diff /tmp/rec/base.txt /tmp/rec/head.txt | grep -c '^>')"; diff /tmp/rec/base.txt /tmp/rec/head.txt | cut -c1-260 | head -80
