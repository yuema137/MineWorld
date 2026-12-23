#!/bin/sh
# CC-d c6 measurements (pr-cc-d-speaking-time.md §5 c6): Market Town, rule and every seat motivated, seeds 1-5,
# 7 days, at --pace 60 and 900, with speaking time and reply consults at a line's end. For each run: the summary,
# and every resident's perceived facts (JSON lines), from which summarize.py reads each `spoke` and
# `conversation-ended` once by event id.
# Usage: measure.sh BINARY OUT_DIR   (run from the repository root)
set -e
BIN=$1
OUT=$2
mkdir -p "$OUT"
PEOPLE="alice bob carol dev erin felix grace hana ivan visitor wanderer"
run() {
  model=$1; pace=$2; seed=$3; shift 3
  dir="$OUT/$model-$pace-$seed"
  rm -rf "$dir"; mkdir -p "$dir"
  "$BIN" run worlds/market-town --headless --seed "$seed" --days 7 --pace "$pace" --save "$dir/save" "$@" > "$dir/summary.txt"
  for person in $PEOPLE; do
    "$BIN" perceived worlds/market-town --save "$dir/save" --person "$person" --json > "$dir/$person.jsonl"
  done
  rm -rf "$dir/save"
  echo "$model $pace $seed done"
}
for pace in 60 900; do
  for seed in 1 2 3 4 5; do run rule "$pace" "$seed" & done
  wait
  for seed in 1 2 3 4 5; do run motivated "$pace" "$seed" --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml & done
  wait
done
