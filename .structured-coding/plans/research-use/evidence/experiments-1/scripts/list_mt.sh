#!/bin/sh
# Writes the Market Town arm list for sweep.sh (experiments-1.md §4): seeds 1..30, 7 days.
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
W=$E/worlds
MOT=cognition/motivated/examples/social-cafe-all-motivated.yaml
for s in $(seq 1 30); do
  echo "mt-base $s 7 worlds/market-town"
  for a in mt-range1500 mt-range6000 mt-cafe-talkban mt-cafe-inviteban mt-spoke-private mt-remember-off \
           mt-placebo-currency mt-shift-late mt-scarce mt-scarce6 mt-norel mt-rel-f5 mt-rel-f20 mt-rel-decl100; do
    echo "$a $s 7 $W/$a"
  done
  echo "mt-nowake $s 7 worlds/market-town --decisions $E/decisions/no-wake-spread.yaml"
  echo "mt-motivated $s 7 worlds/market-town --decisions $MOT"
done
