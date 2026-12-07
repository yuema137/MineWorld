#!/bin/zsh
# B1-DIFF-LM: one session — Market Town copy with Alice's news (worlds/lm-news/market-town), Alice on the LM
# controller, everyone else rule; server + LM controller for MINUTES wall minutes, graceful stop, then the
# union of perceived facts with utterance text (extract.py --keep-text).
# Usage: lm_session.sh MODEL(qwen|luna|rulectl) N MINUTES
# For luna the caller's shell must have OPENAI_API_KEY exported (never printed here).
# Adapted from _trial-a-final/check10.sh (trial-a-social-sim.md check 10).
set -u
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
REPO=/Users/yuema137/mineworld-worktrees/exp-social-1
MW=/Users/yuema137/mineworld-worktrees/_targets/exp-social-1/release/mineworld
WORLD=$E/worlds/lm-news/market-town
DEC=cognition/lm-controller/examples/alice-lm.decisions.yaml
model=$1; n=$2; minutes=$3
PORT=${PORT:-7878}
T=$E/lm/$model-$n
rm -rf $T; mkdir -p $T
cd $REPO
if [ "$model" = rulectl ]; then
  # Control: the same world served the same way with no LM process (Alice falls back to rule).
  $MW server $WORLD --town --listen 127.0.0.1:$PORT --invite exp1-invite --decisions $DEC --save $T/lm > $T/server.log 2>&1 &
  srv=$!
  /bin/sleep $(( minutes * 60 ))
  kill -INT $srv 2>/dev/null; wait $srv
else
  sed "s#127.0.0.1:7878#127.0.0.1:$PORT#" $E/lm/$model.toml > $T/local.toml
  $MW server $WORLD --town --listen 127.0.0.1:$PORT --invite exp1-invite --decisions $DEC --save $T/lm > $T/server.log 2>&1 &
  srv=$!
  /bin/sleep 3
  $MW decisions $WORLD --decisions $DEC --json > $T/seats.json
  MINEWORLD_INVITE=exp1-invite uv run --project $REPO/cognition/lm-controller python -m mineworld_cognition --config $T/local.toml > $T/cognition.log 2>&1 &
  cog=$!
  end=$(( $(date +%s) + minutes * 60 ))
  while [ $(date +%s) -lt $end ] && kill -0 $cog 2>/dev/null; do
    /bin/sleep 15
    if [ "$model" = luna ] && ! /opt/homebrew/bin/python3.12 -I $E/lm/stop_ok.py 1.00; then
      echo "lm_session: spend stop reached" >> $T/cognition.log; break
    fi
  done
  kill -INT $cog 2>/dev/null; wait $cog
  kill -INT $srv 2>/dev/null; wait $srv
  if [ -f $T/calls.jsonl ]; then mkdir -p $E/lm/spend-log; cp $T/calls.jsonl $E/lm/spend-log/$model-$n.jsonl; fi
fi
people=$($MW validate $WORLD | awk '$1=="people" {for (i=2;i<=NF;i++) print $i}' | tr -d ',')
: > $T/all.jsonl
for p in ${=people}; do $MW perceived $WORLD --save $T/lm --person $p --json >> $T/all.jsonl; done
/opt/homebrew/bin/python3.12 -I $E/scripts/extract.py $T/all.jsonl $T --keep-text
grep -c 'Harbor' $T/all.jsonl > $T/harbor-lines.txt
tail -1 $T/cognition.log 2>/dev/null > $T/last-line.txt
rm -f $T/all.jsonl
echo "lm_session: $model $n done $(date)"
