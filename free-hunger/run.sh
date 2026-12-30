#!/bin/bash
# run.sh NAME:SEED ...   fourteen days of each town, all people on `drive`, a town a processor. No model. NAME is a setting of the hunger rule.
set -u; R=$(cd "$(dirname "$0")/.." && pwd); H=$R/free-hunger; O=$R/out; MW=$R/program/mineworld; head=75b61ce0a1c54036abee2daa04440230150f00df; export MW R H O head
mkdir -p "$O"; (cd "$R/program" && sha256sum -c program.sha256) || exit 4; chmod +x "$MW"; cp "$R/program/program.sha256" "$O/"
one() { k=${1%:*}; s=${1#*:}; D=$O/$k-s$s; mkdir "$D"; from=$(date +%s)
  "$MW" run "$H/worlds/$k/mt1-mt" --packs "$R/entities" --headless --seed "$s" --days 14 --decisions "$H/drive.yaml" --save "$D/save" > "$D/run.txt" 2>&1; st=$?
  grep -q '(11 drive)' "$D/run.txt" || st=3
  printf '%s\tmt1-mt\t%s\t14\t%s\n' "$k-s$s" "$s" "$head" > "$D/manifest.tsv"; echo $st > "$D/status.txt"; echo "$k-s$s status $st, $(($(date +%s) - from)) s"; return $st; }
export -f one
printf '%s\n' "$@" | xargs -P "$(nproc)" -I{} bash -c 'one "$0"' {}
