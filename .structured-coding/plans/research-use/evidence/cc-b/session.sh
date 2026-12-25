#!/bin/sh
# CC-b Gate 1 session (pr-conversation-closings §7.1). Usage: session.sh LABEL DECISIONS_FILE CALLS_PER_SEAT_WORLD_DAY [CONSULT_MINUTES]
# Refuses to start when the CC-b luna spend so far (spend.py over this folder) plus the worst case of this session
# (2 world days touched x seats x CALLS cap x US$0.0006) would pass US$1.00, or that worst case alone US$0.50 (Q-CC-9).
set -u
G=/Users/yuema137/mineworld-worktrees/_evidence/cc-b/gate1
REPO=/Users/yuema137/mineworld-worktrees/impl-cc-b
MW=$REPO/target/debug/mineworld
WORLD=/Users/yuema137/mineworld-worktrees/_evidence/cc-b/worlds/gate/mt-jobs-resp
LABEL=$1; DEC=$2; CAP=$3; CM=${4:-0}
T=$G/$LABEL
if [ -e "$T" ]; then echo "session: $T exists" >&2; exit 1; fi
spent=$(python3 -I "$G/spend.py" --usd)
seats=$(grep -c "model: lm" "$DEC")
awk -v s="$spent" -v n="$seats" -v c="$CAP" 'BEGIN { exit !(s + 2 * n * c * 0.0006 <= 1.00 && 2 * n * c * 0.0006 <= 0.50) }' || { echo "session: spend $spent + worst case would pass US\$1.00; not started" >&2; exit 2; }
mkdir -p "$T"
sed -e "s/@CAP@/$CAP/" -e "s/@CM@/$CM/" "$G/luna.toml.in" > "$T/local.toml"
cd "$REPO" || exit 1
"$MW" decisions "$WORLD" --decisions "$DEC" --json > "$T/seats.json" || exit 1
. "$HOME/.config/mineworld/secrets.env"
export OPENAI_API_KEY
test -n "${OPENAI_API_KEY:-}" || { echo "session: no key in the environment" >&2; exit 3; }
date > "$T/started.txt"
(cd "$T" && "$MW" run "$WORLD" --headless --seed 201 --days 1 --save "$T/save" --decisions "$DEC" \
  --cognition -- uv run --project "$REPO/cognition/lm-controller" python -m mineworld_cognition --lockstep \
  --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt")
status=$?
unset OPENAI_API_KEY
date > "$T/ended.txt"
echo "$status" > "$T/status.txt"
python3 -I "$G/spend.py" > "$T/spend-after.txt"
cat "$T/spend-after.txt"
exit "$status"
