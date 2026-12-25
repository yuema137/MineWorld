#!/bin/sh
# Red team 774-771 N3: one fresh luna session that is not the gate's conversation. Market Town, Alice on luna, every
# other resident on rules (trial-A check 10's setup), for SECONDS wall seconds; the key is sourced here only.
# Usage: n3.sh <worktree> <out dir> <seconds>
TREE="$1"; OUT="$2"; SECONDS_RUN="$3"
cd "$TREE" || exit 1
MW=/Users/yuema137/mineworld-worktrees/_targets/b2-impl/debug/mineworld
mkdir -p "$OUT"
git rev-parse HEAD > "$OUT/head.txt"
$MW decisions worlds/market-town --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --json > "$OUT/seats.json"
cp /Users/yuema137/mineworld-worktrees/_evidence/b2-impl/n3/local.toml "$OUT/local.toml"
$MW server worlds/market-town --town --invite n3-invite --listen 127.0.0.1:7979 \
  --decisions cognition/lm-controller/examples/alice-lm.decisions.yaml --save "$OUT/lm" > "$OUT/server.log" 2>&1 &
SERVER=$!
sleep 8
. ~/.config/mineworld/secrets.env
export OPENAI_API_KEY
test -n "$OPENAI_API_KEY" || { echo "no key"; kill -INT $SERVER; exit 2; }
MINEWORLD_INVITE=n3-invite uv run --locked python -m mineworld_cognition --config "$OUT/local.toml" > "$OUT/cognition.log" 2>&1 &
COGNITION=$!
sleep "$SECONDS_RUN"
kill -INT $COGNITION
wait $COGNITION
kill -INT $SERVER
wait $SERVER
tail -2 "$OUT/cognition.log"
