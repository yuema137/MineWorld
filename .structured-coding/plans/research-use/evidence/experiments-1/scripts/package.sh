#!/bin/sh
# Copy the small, reviewable part of the lane's evidence into the plan's evidence directory for the PR:
# scripts, decision list, combined manifest, per-arm metrics without the bulky pair column, result tables,
# LM session summaries (no transcripts of calls). Saves and per-run fact extracts stay in _evidence.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
D=/Users/yuema137/mineworld-worktrees/exp-social-1/.structured-coding/plans/research-use/evidence/experiments-1
rm -rf "$D"
mkdir -p "$D/scripts" "$D/decisions" "$D/metrics" "$D/results" "$D/lm"
cp "$E"/scripts/*.py "$E"/scripts/*.sh "$D/scripts/"
cp "$E"/decisions/*.yaml "$D/decisions/"
cp "$E"/list-*.txt "$D/scripts/"
{
  printf 'arm\tcommit\tworld\tworld_hash\targs\tdecisions\tseed\tdays\tfacts\tfingerprint\tfaults\twall_s\tstatus\n'
  cat "$E"/runs/*/*/manifest.tsv | grep -v '^pilot' | grep -v '^p100'
} > "$D/manifest.tsv"
for m in "$E"/runs/*/metrics.tsv; do
  arm=$(basename "$(dirname "$m")")
  case $arm in pilot*|p100*) continue;; esac
  awk -F'\t' 'NR==1 {for (i=1;i<=NF;i++) if ($i=="_pairs") skip=i} {out=""; for (i=1;i<=NF;i++) if (i!=skip) out=out (out==""?"":"\t") $i; print out}' "$m" > "$D/metrics/$arm.tsv"
done
cp "$E"/results/* "$D/results/"
for s in "$E"/lm/luna-* "$E"/lm/qwen-* "$E"/lm/rulectl-*; do
  [ -d "$s" ] || continue
  n=$(basename "$s")
  mkdir -p "$D/lm/$n"
  cp "$s/counts.tsv" "$s/people.tsv" "$s/last-line.txt" "$s/harbor-lines.txt" "$D/lm/$n/" 2>/dev/null
  zcat < "$s/facts.tsv.gz" | awk -F'\t' '$3=="spoke"' | gzip > "$D/lm/$n/spoke.tsv.gz"
done
cp "$E/lm/spend.py" "$D/lm/"
du -sh "$D"
