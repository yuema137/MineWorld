#!/bin/sh
# The B2 re-ask probe on luna, 4 draws per variant; the key is sourced here only and never printed.
. "$HOME/.config/mineworld/secrets.env"
test -n "$OPENAI_API_KEY" || { echo "OPENAI_API_KEY is not set"; exit 4; }
export OPENAI_API_KEY
EV=.structured-coding/plans/mvp0/dialogue-memory-evidence
LOG=$EV/live-gate-20261207-b2-luna/alice.decisions.jsonl
OUT=$EV/reask-probe-20261207/probe_reask.jsonl
for variant in current split; do
  .venv/bin/python -I "$EV/reask-probe-20261207/probe_reask.py" "$variant" 4 "$LOG" "$OUT"
done
