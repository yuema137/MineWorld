#!/bin/sh
# Probes A and B, 4 each, on luna (key sourced here only) and on the local Qwen 9B pin, for the luna gate's turn 7.
. "$HOME/.config/mineworld/secrets.env"
test -n "$OPENAI_API_KEY" || { echo "OPENAI_API_KEY is not set"; exit 4; }
export OPENAI_API_KEY
cd /Users/yuema137/mineworld-worktrees/impl-dialogue-b-followup || exit 2
LOG=.structured-coding/plans/mvp0/dialogue-memory-evidence/live-gate-20261206-luna/alice.decisions.jsonl
OUT=/Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/g4/probe_ab.jsonl
for model in luna qwen; do
  for variant in A B; do
    .venv/bin/python -I /Users/yuema137/mineworld-worktrees/_scratch/dialogue-b/g4/probe_ab.py "$model" "$variant" 4 "$LOG" "$OUT"
  done
done
