#!/bin/sh
# Batch 1 headless sweeps in planned order, inside one machine slot (CAST_PRIORITY=1, coordinator 2026-12-06).
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
for l in mt ctrl scale duration; do
  echo "batch1: list $l start $(date)"
  sh "$E/scripts/sweep.sh" "$E/list-$l.txt"
  echo "batch1: list $l done $(date)"
done
