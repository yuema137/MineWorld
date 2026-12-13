#!/bin/sh
# One run of one arm: run headless with a save, extract the union of perceived facts, record a manifest
# row, delete the save. Usage: run_one.sh ARM SEED DAYS WORLD_DIR [extra mineworld run args...]
# Extra args are passed verbatim (e.g. --decisions FILE, --packs DIR, --seat-model a=motivated).
# KEEP_SAVE=1 keeps the save (for determinism/replay checks); KEEP_TEXT=1 keeps utterance text.
set -u
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
REPO=/Users/yuema137/mineworld-worktrees/exp-social-2
MW=/Users/yuema137/mineworld-worktrees/_targets/exp-social-2/release/mineworld
PY=/opt/homebrew/bin/python3.12
ARM=$1; SEED=$2; DAYS=$3; WORLD=$4; shift 4
OUT=$E/runs/$ARM/s$SEED-d$DAYS
SAVE=$E/saves/$ARM-s$SEED-d$DAYS
mkdir -p "$OUT" "$E/saves"
rm -rf "$SAVE"
cd "$REPO" || exit 1
# The hosted cadence (operator ruling 2026-12-12): stride 12 s, pace 60 s for Market Town. Phase 1 ran at 30 / 900.
STRIDE=${STRIDE:-12}; PACE=${PACE:-60}
"$MW" run "$WORLD" --headless --seed "$SEED" --days "$DAYS" --stride "$STRIDE" --pace "$PACE" --save "$SAVE" "$@" > "$OUT/run.txt" 2>&1
status=$?
if [ "$status" != 0 ] || ! grep -q '^history' "$OUT/run.txt"; then
  echo "run_one: $ARM seed $SEED failed (status $status); see $OUT/run.txt" >&2
  rm -rf "$SAVE"
  exit 1
fi
PACKS=""
prev=""
for a in "$@"; do
  if [ "$prev" = "--packs" ]; then PACKS="$PACKS --packs $a"; fi
  prev=$a
done
people=$("$MW" validate "$WORLD" $PACKS | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ',')
: > "$SAVE.all.jsonl"
for p in $people; do
  "$MW" perceived "$WORLD" $PACKS --save "$SAVE" --person "$p" --json >> "$SAVE.all.jsonl"
done
if [ "${KEEP_TEXT:-0}" = 1 ]; then
  "$PY" -I "$E/scripts/extract.py" "$SAVE.all.jsonl" "$OUT" --keep-text
else
  "$PY" -I "$E/scripts/extract.py" "$SAVE.all.jsonl" "$OUT"
fi
rm -f "$SAVE.all.jsonl"
# The commit the binary was built from (the worktree's HEAD may carry docs-only commits on top).
commit=${BUILD_COMMIT:-0d446145b}
whash=$(cd "$WORLD" && find . -type f | LC_ALL=C sort | xargs shasum -a 256 | shasum -a 256 | cut -c1-16)
fp=$(awk '/^history/ {print $2 "\t" $5}' "$OUT/run.txt" | tr -d ',')
dec=$(awk '/^\[mineworld\] run/ {match($0, /decisions [0-9a-f]+/); if (RSTART) print substr($0, RSTART+10, RLENGTH-10)}' "$OUT/run.txt")
faults=$(awk '/^faults/ {print $2}' "$OUT/run.txt")
wall=$(awk '/^wall/ {print $2}' "$OUT/run.txt")
[ -n "$dec" ] || dec=world-default
printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$ARM" "$commit" "$WORLD" "$whash" "$*" "$dec" "$SEED" "$DAYS" "$fp" "$faults" "$wall" "$status" > "$OUT/manifest.tsv"
if [ "${KEEP_SAVE:-0}" != 1 ]; then rm -rf "$SAVE"; fi
