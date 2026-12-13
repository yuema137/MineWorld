#!/bin/sh
# Copy the reviewable part of exp-social-2's evidence into the plan's evidence directory: scripts, decision lists,
# run lists, the combined manifest, per-arm metrics without the bulky pair column, T3 per-run tables, results.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
D=/Users/yuema137/mineworld-worktrees/exp-social-2/.structured-coding/plans/research-use/evidence/experiments-2
rm -rf "${D:?}"
mkdir -p "$D/scripts" "$D/decisions" "$D/metrics" "$D/results" "$D/t3"
cp "$E"/scripts/*.py "$E"/scripts/*.sh "$D/scripts/"
cp "$E"/decisions/*.yaml "$D/decisions/"
cp "$E"/list-*.txt "$D/scripts/"
{
  printf 'arm\tcommit\tworld\tworld_hash\targs\tdecisions\tseed\tdays\tfacts\tfingerprint\tfaults\twall_s\tstatus\n'
  cat "$E"/runs/*/*/manifest.tsv
} > "$D/manifest.tsv"
for m in "$E"/runs/*/metrics.tsv; do
  arm=$(basename "$(dirname "$m")")
  awk -F'\t' 'NR==1 {for (i=1;i<=NF;i++) if ($i=="_pairs") skip=i} {out=""; for (i=1;i<=NF;i++) if (i!=skip) out=out (out==""?"":"\t") $i; print out}' "$m" > "$D/metrics/$arm.tsv"
done
for t in "$E"/runs/t3-*/t3.tsv; do cp "$t" "$D/t3/$(basename "$(dirname "$t")").tsv"; done
cp "$E"/results/* "$D/results/"
du -sh "$D"
