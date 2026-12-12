#!/bin/sh
# Run every line of an arm list (ARM SEED DAYS WORLD [ARGS...]), two at a time, skipping runs whose
# facts.tsv.gz already exists (resume). Usage: sweep.sh LISTFILE
# Run under cast-slots/with-slot.sh: one slot, two single-threaded runs inside it (coordinator, 2026-12-06).
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
LIST=$1
grep -v '^#' "$LIST" | grep -v '^$' | while read -r arm seed days rest; do
  if [ -f "$E/runs/$arm/s$seed-d$days/facts.tsv.gz" ]; then continue; fi
  echo "$arm $seed $days $rest"
done | xargs -P 2 -L 1 "$E/scripts/run_one.sh"
