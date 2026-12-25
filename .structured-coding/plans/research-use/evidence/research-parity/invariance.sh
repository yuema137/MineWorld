#!/bin/sh
# RP-b1 §7.2 cadence invariance: Market Town, seeds 1-5, 3 days, at --pace 60, 300 and 900, rule only and every
# seat motivated (seeds 1-3), with reply consults on. Prints one line per run: model, pace, seed, then the counts of
# the per-kind facts the relation is checked on, read from `run`'s summary (`facts <type> N`, `requests buy accepted`).
# Usage: invariance.sh BINARY OUT_DIR   (run from the repository root)
set -e
BIN=$1
OUT=$2
mkdir -p "$OUT"
KINDS="conversation-started spoke walk-started invited joined-group-activity relationship-changed became-acquainted sat-down sold items-consumed meal-ended"
run() {
  model=$1; pace=$2; seed=$3; shift 3
  "$BIN" run worlds/market-town --headless --seed "$seed" --days 3 --pace "$pace" "$@" > "$OUT/$model-$pace-$seed.txt"
  line="$model $pace $seed"
  for kind in $KINDS; do
    n=$(awk -v k="$kind" '$1 == "facts" && $2 == k { print $3 }' "$OUT/$model-$pace-$seed.txt")
    line="$line $kind=${n:-0}"
  done
  echo "$line"
}
for pace in 60 300 900; do
  for seed in 1 2 3 4 5; do run rule "$pace" "$seed" & done
  wait
  for seed in 1 2 3; do run motivated "$pace" "$seed" --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml & done
  wait
done
