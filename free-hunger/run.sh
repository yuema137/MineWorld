#!/bin/bash
# Fifty towns of fourteen days whose people are all on `drive`: ten settings of the hunger rule, five seeds each. No model.
set -u; R=$(cd "$(dirname "$0")/.." && pwd); H=$R/free-hunger; O=$R/out; MW=$R/target/release/mineworld; head=d9dfec544698c3cc85b5126853ba4cef4217e1b5; export MW R H O head
mkdir -p "$O"; sha256sum "$MW" | cut -d' ' -f1 > "$O/program.sha256"
one() { k=$1; s=$2; D=$O/$k-s$s; mkdir "$D"
  "$MW" run "$H/worlds/$k/mt1-mt" --packs "$R/entities" --headless --seed "$s" --days 14 --decisions "$H/drive.yaml" --save "$D/save" > "$D/run.txt" 2>&1; st=$?
  grep -q '(11 drive)' "$D/run.txt" || st=3
  printf '%s\tmt1-mt\t%s\t14\t%s\n' "$k-s$s" "$s" "$head" > "$D/manifest.tsv"; echo $st > "$D/status.txt"; echo "$(date +%H:%M) $k-s$s status $st"; return $st; }
export -f one
for k in e0-l140 e300-l140 e300-l70 e300-l280 e200-l140 e400-l140 e200-l70 e200-l280 e400-l70 e400-l280; do for s in 101 102 103 104 105; do echo "$k $s"; done; done | xargs -P "$(nproc)" -L 1 bash -c 'one "$0" "$1"'
# Not part of the reading: the adopted setting on six other seeds, only to write down when people usually eat, for the towns of the next experiment.
mkdir "$O/habits"; for s in 900 106 107 108 109 110; do echo "e300-l140 $s"; done | O="$O/habits" xargs -P "$(nproc)" -L 1 bash -c 'one "$0" "$1"'
