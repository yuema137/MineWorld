#!/bin/sh
# The cost re-estimate session (plan section 8, phase 2c; research-plan section 7 measured basis).
# Runs ONLY after CC-a (#815), CC-b (#819), #820, G-24 and G-25 have merged and the binary and the LM controller are rebuilt
# from a head containing them; the coordinator gives the go. Metered against the US$100 cap and gated like any
# other LM run: explore.sh refuses to start at or above the exploratory allowance (ALLOW_USD, default 3.00).
#
# Design: round 1's session again, on the closings worlds (worlds-v7, conversation v7 with the research content
# longest_minutes 53 + part_after_length), same seed (201), same decision list and days, so the before/after
# comparison is direct: T3 response, fine in force, the six workers on luna, 2 world days.
#
# Usage: reestimate.sh [LABEL]   (default x-reestimate-t3-resp-on-s201)
set -u
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
X=$E/explore
PY=/opt/homebrew/bin/python3.12
LABEL=${1:-x-reestimate-t3-resp-on-s201}
WORLD=$E/worlds-v7/mt-jobs-resp
DEC=$X/t3-resp-on-lm6.yaml
DAYS=2
LM_SEAT_DAYS=12   # 6 LM seats x 2 days
test -d "$WORLD" || { echo "reestimate: $WORLD missing; run make_variants.py ... worlds-v7 --closings" >&2; exit 1; }
grep -q 'longest_minutes: 53' "$WORLD/configure/conversation.yaml" || { echo "reestimate: no closings content" >&2; exit 1; }
"$X/explore.sh" "$LABEL" "$WORLD" 201 "$DAYS" "$DEC"
status=$?
T=$X/$LABEL
[ -f "$T/facts.tsv.gz" ] || { echo "reestimate: no facts extracted (status $status)" >&2; exit 1; }
ids=$("$PY" -I "$E/scripts/lm_speakers.py" "$WORLD" "$T/seats.json" "$T/people.tsv") || exit 1
{
  echo "# cost re-estimate: $LABEL (status $status)"
  "$PY" -I "$X/spend.py"
  echo "## loop share (gate B = 0.10, LM speakers $ids)"
  "$PY" -I "$E/scripts/loop_share.py" --lm-speakers "$ids" --out "$T/degeneracy.tsv" "$LABEL=$T/facts.tsv.gz"
  echo "## closings (CC-a how), LM conversations"
  "$PY" -I "$E/scripts/closings.py" --lm-speakers "$ids" "$LABEL=$T/facts.tsv.gz"
  echo "## closings, all conversations (reference)"
  "$PY" -I "$E/scripts/closings.py" "$LABEL=$T/facts.tsv.gz"
  echo "## this session's cost per LM seat-day ($LM_SEAT_DAYS LM seat-days)"
  "$PY" -I "$X/session_cost.py" "$T/calls.jsonl" "$LM_SEAT_DAYS"
} | tee "$T/reestimate.txt"
shasum -a 256 "$T/degeneracy.tsv" > "$T/degeneracy.tsv.sha256"
exit "$status"
