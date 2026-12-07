#!/bin/zsh
# Batch 1, last part, inside one priority slot: determinism reruns and replays, then the three qwen sessions
# (local model, heavy) with the rule-only control session alongside on another port (light, no model).
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
echo "batch1b: determinism start $(date)"
sh $E/scripts/determinism.sh
echo "batch1b: determinism done $(date)"
PORT=7880 zsh $E/scripts/lm_session.sh rulectl 1 20 &
ctl=$!
for n in 1 2 3; do PORT=7879 zsh $E/scripts/lm_session.sh qwen $n 20; done
wait $ctl
echo "batch1b: lm done $(date)"
