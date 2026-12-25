#!/bin/sh
# Probes A and B, 4 each, on luna (key sourced here only) and on the local Qwen 9B pin, for the luna gate's turn 7.
. "$HOME/.config/mineworld/secrets.env"
test -n "$OPENAI_API_KEY" || { echo "OPENAI_API_KEY is not set"; exit 4; }
export OPENAI_API_KEY
# Run from the repository root at 08fb3d294, whose prompt carried the §11.29 sentence (removed since by #718).
# The checker inside probe_ab2.py is the first run's, stricter than the spec; recheck_b.py re-scores B as specified.
EV=.structured-coding/plans/mvp0/dialogue-memory-evidence
LOG=$EV/live-gate-20261206-luna/alice.decisions.jsonl
OUT=${1:?"usage: probe_ab.sh <out.jsonl> (never the committed probe_ab.jsonl)"}
for model in luna qwen; do
  for variant in A B; do
    .venv/bin/python -I "$EV/attribution-probe-ab-20261206/probe_ab2.py" "$model" "$variant" 4 "$LOG" "$OUT"
  done
done
