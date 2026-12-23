#!/bin/sh
# RP-a a6: one Market Town arm, rule only. Runs headless with a save, extracts the union of every person's
# perceived facts, and writes walkstats.json, daylife.txt and run.txt into OUT; the save is deleted.
# Usage: run_arm.sh MW_BINARY REPO SEED DAYS OUT
set -u
MW=$1; REPO=$2; SEED=$3; DAYS=$4; OUT=$5
HERE=$(cd "$(dirname "$0")" && pwd)
PY=/opt/homebrew/bin/python3.12
SAVE=$OUT/save
mkdir -p "$OUT"
rm -rf "$SAVE"
cd "$REPO" || exit 1
start=$(date +%s)
"$MW" run worlds/market-town --headless --seed "$SEED" --days "$DAYS" --save "$SAVE" > "$OUT/run.txt" 2>&1 || exit 1
end=$(date +%s)
echo "wall_s $((end - start))" >> "$OUT/run.txt"
people=$("$MW" validate worlds/market-town | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ',')
: > "$OUT/all.jsonl"
for p in $people; do
  "$MW" perceived worlds/market-town --save "$SAVE" --person "$p" --json >> "$OUT/all.jsonl"
done
"$PY" -I "$HERE/walkstats.py" "$OUT/all.jsonl" > "$OUT/walkstats.json"
"$PY" -I "$HERE/extract.py" "$OUT/all.jsonl" "$OUT" > /dev/null
"$PY" -I "$HERE/daylife.py" --days "$DAYS" "s$SEED=$OUT/facts.tsv.gz" > "$OUT/daylife.txt" 2>&1
rm -rf "$SAVE" "$OUT/all.jsonl"
