set -uo pipefail
T=$PWD/.t; W=$1; D=$2; mkdir -p /tmp/pics; Y=presentation/mineworld-default/3D/furniture/furnishings.yaml
if [ "$W" = old ]; then cp $T/old.yaml $Y; else sed -i "s/\"model\": \"round_pedestal_table_01\", \"front_md\": 210000/\"model\": \"round_pedestal_table_01\", \"front_md\": $W/" $Y; fi
grep -n '"table' -A1 $Y | head -8
cp $T/move48.gd clients/3d-spike/scripts/checks/move48.gd; cd clients/3d-spike; godot --headless --import --path . >/dev/null 2>&1
timeout 19800 godot --headless --fixed-fps 60 --path . --script res://scripts/checks/move48.gd -- "$D" > /tmp/pics/count.txt 2>&1; echo exit $?
grep -vE "^AT|^SAT" /tmp/pics/count.txt | cut -c1-600 | tail -60; grep -c ^SAT /tmp/pics/count.txt; grep -c ^AT /tmp/pics/count.txt; grep -q "COUNT END" /tmp/pics/count.txt
