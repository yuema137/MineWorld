#!/bin/sh
# Exploratory phase 2c (plan section 8): one luna lockstep session, kept save, extraction with text.
# Usage: explore.sh LABEL WORLD_DIR SEED DAYS DECISIONS_FILE
# Refuses to start once the exploratory spend (spend.py over this folder) reaches ALLOW_USD (default 3.00).
set -u
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
X=$E/explore
REPO=/Users/yuema137/mineworld-worktrees/exp-social-2
MW=/Users/yuema137/mineworld-worktrees/_targets/exp-social-2/release/mineworld
PY=/opt/homebrew/bin/python3.12
LABEL=$1; WORLD=$2; SEED=$3; DAYS=$4; DEC=$5
ALLOW=${ALLOW_USD:-3.00}
T=$X/$LABEL
if [ -e "$T" ]; then echo "explore: $T exists" >&2; exit 1; fi
"$PY" -I "$X/stop_ok.py" "$ALLOW" || { echo "explore: exploratory spend at or above US\$$ALLOW; not started" >&2; exit 2; }
mkdir -p "$T"
cp "$X/luna.toml" "$T/local.toml"
cd "$REPO" || exit 1
"$MW" decisions "$WORLD" --decisions "$DEC" --json > "$T/seats.json" || exit 1
. "$HOME/.config/mineworld/secrets.env"
export OPENAI_API_KEY
test -n "${OPENAI_API_KEY:-}" || { echo "explore: no key in the environment" >&2; exit 3; }
date > "$T/started.txt"
# The hosted cadence (operator ruling 2026-12-12, research-parity audit): stride 12 s, pace 60 s for Market Town,
# as the game hosts it. The 2026-12-09 session ran at the old 30 / 900.
STRIDE=${STRIDE:-12}; PACE=${PACE:-60}
"$MW" run "$WORLD" --headless --seed "$SEED" --days "$DAYS" --stride "$STRIDE" --pace "$PACE" --save "$T/save" --decisions "$DEC" \
  --cognition -- uv run --project "$REPO/cognition/lm-controller" python -m mineworld_cognition --lockstep \
  --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt"
status=$?
unset OPENAI_API_KEY
date > "$T/ended.txt"
echo "$status" > "$T/status.txt"
people=$("$MW" validate "$WORLD" | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ',')
: > "$T/all.jsonl"
for p in $people; do
  "$MW" perceived "$WORLD" --save "$T/save" --person "$p" --json >> "$T/all.jsonl"
done
"$PY" -I "$E/scripts/extract.py" "$T/all.jsonl" "$T" --keep-text
gzip -f "$T/all.jsonl"
printf '%s\t%s\t%s\t%s\t%s\t%s\tstride=%s pace=%s\n' "$LABEL" "$WORLD" "$SEED" "$DAYS" "$DEC" "$status" "$STRIDE" "$PACE" > "$T/manifest.tsv"
"$PY" -I "$X/spend.py" > "$T/spend-after.txt"
cat "$T/spend-after.txt"
exit "$status"
