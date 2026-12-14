#!/bin/sh
# q900 for motivated (RP-b1 b3, pr-research-parity.md §5.3): Market Town, every seat motivated, seeds 1-5, 30 days,
# pace 900, on the instrumented build (RP_Q900 prints "RPQ 1" for a consult whose choice was not staying).
set -e
cd /Users/yuema137/mineworld-worktrees/impl-rp-b1
cargo build -q -p mineworld-cli --bin mineworld
OUT=/Users/yuema137/mineworld-worktrees/_evidence/rp-b1
for seed in 1 2 3 4 5; do
  RP_Q900=1 target/debug/mineworld run worlds/market-town --headless --seed $seed --days 30 \
    --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml 2> $OUT/q900-seed-$seed.err > $OUT/q900-seed-$seed.out
  acted=$(grep -c "^RPQ 1" $OUT/q900-seed-$seed.err || true)
  total=$(grep -c "^RPQ " $OUT/q900-seed-$seed.err || true)
  echo "seed $seed: $acted of $total consults reaching the choice chose something other than staying"
  rm $OUT/q900-seed-$seed.err
done
