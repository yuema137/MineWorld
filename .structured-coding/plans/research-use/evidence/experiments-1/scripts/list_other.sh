#!/bin/sh
# Writes the Social Café / Lakeside arm list (B1-ENC/NET robustness, B1-CTRL, B1-COORD), seeds 1..30,
# 7 days, and the scaling and duration lists (B1-SCALE). Usage: list_other.sh ctrl|scale|duration
E=/Users/yuema137/mineworld-worktrees/_evidence/exp-social-1
W=$E/worlds
MOT=cognition/motivated/examples/social-cafe-all-motivated.yaml
LKP="--packs entities --packs presentation/mineworld-default"
HALF_SC="--seat-model alice=motivated --seat-model carol=motivated --seat-model erin=motivated --seat-model grace=motivated --seat-model ivan=motivated"
HALF_LK="--seat-model alba=motivated --seat-model celia=motivated --seat-model elin=motivated --seat-model greta=motivated --seat-model ines=motivated"
case $1 in
ctrl)
  for s in $(seq 1 30); do
    echo "sc-rule $s 7 worlds/social-cafe"
    echo "sc-motivated $s 7 worlds/social-cafe --decisions $MOT"
    echo "sc-half $s 7 worlds/social-cafe $HALF_SC"
    echo "sc-norel-motivated $s 7 $W/sc-norel --decisions $MOT"
    echo "sc-norel-rule $s 7 $W/sc-norel"
    echo "lk-rule $s 7 worlds/lakeside $LKP"
    echo "lk-motivated $s 7 worlds/lakeside $LKP --decisions $MOT"
    echo "lk-half $s 7 worlds/lakeside $LKP $HALF_LK"
    echo "lk-norel-motivated $s 7 $W/lk-norel/lakeside $LKP --decisions $MOT"
  done ;;
scale)
  for s in $(seq 1 10); do
    for w in mt-nb mt-nb-x4 mt-nb-x8; do echo "pop-$w $s 7 $W/$w --stride 100"; done
  done ;;
duration)
  for s in $(seq 1 30); do echo "dur-mt $s 3 worlds/market-town"; done
  for s in $(seq 1 10); do echo "dur-mt $s 30 worlds/market-town"; echo "dur-half $s 30 $W/mt-rel-halflife30"; done
  for s in $(seq 1 5); do echo "dur-mt $s 300 worlds/market-town"; done ;;
esac
