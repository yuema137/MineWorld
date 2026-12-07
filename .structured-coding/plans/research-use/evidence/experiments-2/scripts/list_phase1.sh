#!/bin/sh
# Phase 1 of research-plan-social-sim §8: scripted baselines toward levels 2-3 (no model). Seeds 1..30.
#   T1  mt-two-quarters-decay30 at declined_regard -30 (default) / 0 / -100, rule and motivated, 14 days;
#       Social Cafe rule and motivated, 14 days (robustness).
#   T2  the news worlds (hub, peripheral), rule and motivated, 3 days: H2.5 and the scripted H2.1 baselines.
#   T3  persuasion world: rule and motivated at stance 300/500/700, 7 days; the advocate world at 500;
#       response world on/off, rule and motivated, 3 days.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-2
W=$E/worlds
D=$E/decisions
MOT=cognition/motivated/examples/social-cafe-all-motivated.yaml
for s in $(seq 1 30); do
  for w in mt-two-quarters-decay30 mt-two-quarters-decay30-decl0 mt-two-quarters-decay30-decl100; do
    echo "t1-$w-rule $s 14 $W/$w"
    echo "t1-$w-motivated $s 14 $W/$w --decisions $MOT"
  done
  echo "t1-sc-rule $s 14 worlds/social-cafe"
  echo "t1-sc-motivated $s 14 worlds/social-cafe --decisions $MOT"
  for w in t2-news-hub t2-news-peripheral; do
    echo "$w-rule $s 3 $W/$w"
    echo "$w-motivated $s 3 $W/$w --decisions $MOT"
  done
  for m in rule motivated; do
    for p in 300 500 700; do echo "t3-ballot-$m-p$p $s 7 $W/mt-jobs-ballot --decisions $D/t3-$m-p$p.yaml"; done
    echo "t3-advocate-$m-p500 $s 7 $W/mt-jobs-ballot-advocate --decisions $D/t3-$m-p500.yaml"
    for a in on off; do echo "t3-resp-$a-$m $s 3 $W/mt-jobs-resp --decisions $D/t3-resp-$a-$m.yaml"; done
  done
done
