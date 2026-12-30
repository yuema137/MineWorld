#!/bin/bash
# Seven world days with every switch on; the model is standin.py on this machine: no key, no money. It says nothing about people.
set -u; REPO=$(cd "$(dirname "$0")/.." && pwd); H=$REPO/free-run; MW=$REPO/target/release/mineworld; T=$REPO/out; DAYS=${1:-7}; SEED=900
mkdir -p "$T/packs"; cp -R "$REPO/entities/traits-mbti" "$T/packs/"; export MINEWORLD_PACKS=$T/packs ANTHROPIC_API_KEY=made-up PYTHONDONTWRITEBYTECODE=1
python3 "$H/standin.py" "$T/port" "$H/mt1-mt" 5 & model=$!; trap 'kill $model' EXIT
for _ in $(seq 100); do [ -s "$T/port" ] && break; sleep .1; done; [ -s "$T/port" ] || { echo "the stand-in did not start"; exit 2; }
sed "s/PORT/$(cat "$T/port")/" "$H/everything.toml" > "$T/local.toml"
"$MW" decisions "$H/mt1-mt" --decisions "$H/seats.yaml" --json > "$T/seats.json" || exit 2
(while sleep 300 > /dev/null 2>&1; do echo "$(date +%H:%M) calls $(cat "$T"/calls.jsonl* 2>/dev/null | wc -l)"; done) & pace=$!
timeout 19200 "$MW" run "$H/mt1-mt" --headless --seed $SEED --days "$DAYS" --step 12 --pace 60 --save "$T/save" --decisions "$H/seats.yaml" \
  --cognition -- "$REPO/.venv/bin/python" -m mineworld_cognition --lockstep --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt"
status=$?; kill $pace; echo $status > "$T/status.txt"; tail -5 "$T/stderr.txt"
for p in $("$MW" validate "$H/mt1-mt" | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ','); do "$MW" perceived "$H/mt1-mt" --save "$T/save" --person "$p" --json >> "$T/all.jsonl"; done
echo "status $status"; exit $status
