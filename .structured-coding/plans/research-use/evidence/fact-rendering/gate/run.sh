#!/bin/sh
# FR-1 Gate 1 (pr-fr-worded-facts.md §9.3): one luna lockstep session of the treatment world for one world day,
# the baseline's seed, seats, decisions and cadence (x-t3-resp-on-s201: stride 30, pace 900), with a token cap
# that keeps the spend under the US$0.90 hard stop. Bulky output under $EVIDENCE/fact-rendering/gate/<label>.
# Usage: EVIDENCE=<evidence root> OPENAI_API_KEY=... run.sh LABEL [CONFIG]
# (EVIDENCE holds the worlds, the decisions file and the output; the checkout is the one this script is in; CONFIG: a file beside this script, default luna-gate.toml; the N2 re-Gate
# passes luna-regate.toml, its US$0.75 cap)
set -u
LABEL=$1
CONFIG=${2:-luna-gate.toml}
E=${EVIDENCE:?set EVIDENCE to the evidence root}
G=$E/fact-rendering/gate
T=$G/$LABEL
REPO=$(git -C "$(dirname "$0")" rev-parse --show-toplevel) || exit 1
MW=$REPO/target/release/mineworld
WORLD=$E/fact-rendering/worlds/mt-jobs-resp-fr1
DEC=$E/exp-social-2/explore/t3-resp-on-lm6.yaml
if [ -e "$T" ]; then echo "gate: $T exists" >&2; exit 1; fi
mkdir -p "$T"
cp "$REPO/.structured-coding/plans/research-use/evidence/fact-rendering/gate/$CONFIG" "$T/local.toml" || exit 1
cd "$REPO" || exit 1
"$MW" decisions "$WORLD" --decisions "$DEC" --json > "$T/seats.json" || exit 1
test -n "${OPENAI_API_KEY:-}" || { echo "gate: no key in the environment" >&2; exit 3; }
date > "$T/started.txt"
"$MW" run "$WORLD" --headless --seed 201 --days 1 --stride 30 --pace 900 --save "$T/save" --decisions "$DEC" \
  --cognition -- uv run --project "$REPO/cognition/lm-controller" python -m mineworld_cognition --lockstep \
  --config "$T/local.toml" > "$T/run.txt" 2> "$T/stderr.txt"
status=$?
unset OPENAI_API_KEY
date > "$T/ended.txt"
echo "$status" > "$T/status.txt"
printf 'label\t%s\nworld\t%s\nseed\t201\ndays\t1\nbuild\t%s\nwordings\t%s\nstatus\t%s\n' "$LABEL" "$WORLD" \
  "$(git -C "$REPO" rev-parse HEAD)" \
  "$(shasum -a 256 "$REPO/systems/installed/tests/wordings.fingerprint" | cut -d' ' -f1)" "$status" > "$T/manifest.tsv"
exit "$status"
