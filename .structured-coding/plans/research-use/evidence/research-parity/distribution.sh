#!/bin/sh
# Red team A-2: per-kind counts at 900 s, seeds 1-5, 3 days, Market Town rule only, without reply consults:
# base (b3 head, the independent draws) against A (the joint roll), each built in its own tree.
set -e
E=/Users/yuema137/mineworld-worktrees/_evidence/rp-b1
KINDS="conversation-started spoke walk-started invited joined-group-activity relationship-changed became-acquainted sat-down sold items-consumed person-entered-place"
for tree in base a; do
  (cd $E/tree-$tree && CARGO_TARGET_DIR=$E/target-$tree cargo build -q -p mineworld-cli --bin mineworld)
done
for tree in base a; do
  for seed in 1 2 3 4 5; do
    (cd $E/tree-$tree && $E/target-$tree/debug/mineworld run worlds/market-town --headless --seed $seed --days 3 > $E/dist-$tree-$seed.txt) &
  done
  wait
  for seed in 1 2 3 4 5; do
    line="$tree 900 $seed"
    for kind in $KINDS; do
      n=$(awk -v k="$kind" '$1 == "facts" && $2 == k { print $3 }' $E/dist-$tree-$seed.txt)
      line="$line $kind=${n:-0}"
    done
    echo "$line"
  done
done
