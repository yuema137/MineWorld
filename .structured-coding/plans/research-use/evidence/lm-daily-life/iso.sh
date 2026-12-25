#!/bin/sh
# LDL isolation session (operator ruling 2026-12-13, "照建议：先合并，再分离重跑"): Gate 1's session (session.sh: world,
# seed 201, 2 days, stride 12 / pace 60, round 1's luna.toml) with every seat on luna (all-lm.yaml), so no rule
# neighbour speaks. Budget about US$0.5 with a HARD STOP: a watcher meters this session's cassette every 10 s and
# stops the run once it reaches STOP_USD; a stopped run is INCONCLUSIVE. Usage:
#   iso.sh LABEL DAYS CALLS_PER_SEAT_WORLD_DAY STOP_USD THINK_EVERY_MINUTES
# STOP_USD is metered over every session under $G (the arms share one hard stop). THINK_EVERY_MINUTES 0 is the arm with
# the interim rhythm off (operator, 2026-12-13).
set -u
H=$(cd "$(dirname "$0")" && pwd)
G=/Users/yuema137/mineworld-worktrees/_evidence/lm-daily-life/iso
REPO=/Users/yuema137/mineworld-worktrees/impl-ldl
MW=$REPO/target/debug/mineworld
WORLD=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/worlds-v7/mt-jobs-resp
LUNA=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2/explore/luna.toml
DEC=$H/all-lm.yaml
LABEL=$1; DAYS=$2; CAP=$3; STOP=$4; THINK=$5
T=$G/$LABEL
if [ -e "$T" ]; then echo "iso: $T exists" >&2; exit 1; fi
grep -q 'longest_minutes: 53' "$WORLD/configure/conversation.yaml" || { echo "iso: no closings content" >&2; exit 1; }
grep -q '^\[controller\]' "$LUNA" || { echo "iso: $LUNA has no [controller] table" >&2; exit 1; }
mkdir -p "$T"
{ awk -v t="$THINK" '{ print } /^\[controller\]/ { print "think_every_minutes = " t }' "$LUNA"
  echo "calls_per_world_day = $CAP"; } > "$T/local.toml"
git -C "$REPO" rev-parse HEAD > "$T/head.txt"
git -C "$REPO" status --short -- cognition > "$T/tree.txt"
cd "$REPO" || exit 1
"$MW" decisions "$WORLD" --decisions "$DEC" --json > "$T/seats.json" || exit 1
. "$HOME/.config/mineworld/secrets.env"
export OPENAI_API_KEY
test -n "${OPENAI_API_KEY:-}" || { echo "iso: no key in the environment" >&2; exit 3; }
date > "$T/started.txt"
(cd "$T" && exec "$MW" run "$WORLD" --headless --seed 201 --days "$DAYS" --stride 12 --pace 60 --save "$T/save" \
  --decisions "$DEC" --cognition -- uv run --project "$REPO/cognition/lm-controller" python -m mineworld_cognition \
  --lockstep --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt") &
run=$!
unset OPENAI_API_KEY
while kill -0 "$run" 2>/dev/null; do
  usd=$(python3 -I "$H/spend.py" "$G" --usd)
  if awk -v u="$usd" -v s="$STOP" 'BEGIN { exit !(u >= s) }'; then
    echo "iso: spend US\$$usd reached the hard stop US\$$STOP; stopping the run" | tee "$T/hard-stop.txt" >&2
    kill "$run"
    break
  fi
  sleep 10
done
wait "$run"
status=$?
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
