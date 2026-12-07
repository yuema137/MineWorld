#!/bin/sh
# Determinism: rerun seeds 1-3 of seven arms (list-det.txt) under det-* names, compare fingerprints with the
# original runs, and replay three kept saves byte for byte. Writes results/determinism.tsv and replay.txt.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
MW=/Users/yuema137/mineworld-worktrees/_targets/exp-social-1/release/mineworld
REPO=/Users/yuema137/mineworld-worktrees/exp-social-1
sh "$E/scripts/sweep.sh" "$E/list-det.txt"
mkdir -p "$E/results"
{
  printf 'arm\tseed\toriginal fingerprint\trerun fingerprint\tsame\n'
  for d in "$E"/runs/det-*/s*-d7; do
    arm=$(basename "$(dirname "$d")" | sed 's/^det-//')
    run=$(basename "$d")
    a=$(cut -f10 "$E/runs/$arm/$run/manifest.tsv")
    b=$(cut -f10 "$d/manifest.tsv")
    same=no; [ "$a" = "$b" ] && same=yes
    printf '%s\t%s\t%s\t%s\t%s\n' "$arm" "$run" "$a" "$b" "$same"
  done
} > "$E/results/determinism.tsv"
cd "$REPO" || exit 1
: > "$E/results/replay.txt"
for spec in "mt-base worlds/market-town" "mt-shift-late $E/worlds/mt-shift-late" "sc-motivated worlds/social-cafe"; do
  set -- $spec
  KEEP_SAVE=1 "$E/scripts/run_one.sh" "replay-$1" 2 7 "$2" $( [ "$1" = sc-motivated ] && echo --decisions cognition/motivated/examples/social-cafe-all-motivated.yaml )
  echo "== $1 seed 2" >> "$E/results/replay.txt"
  "$MW" replay "$2" --save "$E/saves/replay-$1-s2-d7" 2>&1 | tail -2 >> "$E/results/replay.txt"
  rm -rf "$E/saves/replay-$1-s2-d7"
done
