#!/bin/sh
# LDL's live check and Gate 1 (pr-lm-daily-life §9): the experiments' `reestimate.sh` session (worlds-v7/mt-jobs-resp,
# seed 201, the six workers on luna, round 1's luna.toml, explore.sh's hosted cadence stride 12 / pace 60) on LDL's
# exact head, plus `calls_per_world_day` as CC-b's Gate. Usage:
#   session.sh LABEL DECISIONS_FILE DAYS CALLS_PER_SEAT_WORLD_DAY
# Refuses to start when LDL's luna spend so far plus this session's worst case ((DAYS + 1) world days touched x seats x
# CALLS cap x US$0.0006) would pass US$1.00 (§13: total <= US$1.00).
set -u
H=$(cd "$(dirname "$0")" && pwd)
G=/Users/yuema137/mineworld-worktrees/_evidence/lm-daily-life/gate
REPO=/Users/yuema137/mineworld-worktrees/impl-ldl
MW=$REPO/target/debug/mineworld
WORLD=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/worlds-v7/mt-jobs-resp
LUNA=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/explore/luna.toml
LABEL=$1; DEC=$2; DAYS=$3; CAP=$4
T=$G/$LABEL
if [ -e "$T" ]; then echo "session: $T exists" >&2; exit 1; fi
grep -q 'longest_minutes: 53' "$WORLD/configure/conversation.yaml" || { echo "session: no closings content" >&2; exit 1; }
mkdir -p "$G"
spent=$(python3 -I "$H/spend.py" "$G" --usd)
seats=$(grep -c "model: lm" "$DEC")
awk -v s="$spent" -v n="$seats" -v c="$CAP" -v d="$DAYS" 'BEGIN { exit !(s + (d + 1) * n * c * 0.0006 <= 1.00) }' \
  || { echo "session: spend $spent + worst case would pass US\$1.00; not started" >&2; exit 2; }
mkdir -p "$T"
{ cat "$LUNA"; echo "calls_per_world_day = $CAP"; } > "$T/local.toml"
git -C "$REPO" rev-parse HEAD > "$T/head.txt"
git -C "$REPO" status --short -- cognition > "$T/tree.txt"
cd "$REPO" || exit 1
"$MW" decisions "$WORLD" --decisions "$DEC" --json > "$T/seats.json" || exit 1
. "$HOME/.config/mineworld/secrets.env"
export OPENAI_API_KEY
test -n "${OPENAI_API_KEY:-}" || { echo "session: no key in the environment" >&2; exit 3; }
date > "$T/started.txt"
(cd "$T" && "$MW" run "$WORLD" --headless --seed 201 --days "$DAYS" --stride 12 --pace 60 --save "$T/save" \
  --decisions "$DEC" --cognition -- uv run --project "$REPO/cognition/lm-controller" python -m mineworld_cognition \
  --lockstep --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt")
status=$?
unset OPENAI_API_KEY
date > "$T/ended.txt"
echo "$status" > "$T/status.txt"
people=$("$MW" validate "$WORLD" | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ',')
: > "$T/all.jsonl"
for p in $people; do
  "$MW" perceived "$WORLD" --save "$T/save" --person "$p" --json >> "$T/all.jsonl"
done
python3 -I "$H/spend.py" "$G" > "$T/spend-after.txt"
cat "$T/spend-after.txt"
exit "$status"
