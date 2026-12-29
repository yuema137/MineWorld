set -u
O=$PWD/out; mkdir -p "$O"; C=clients/3d-spike/scripts/checks; K=presentation/mineworld-default/3D
cp run32/zz_lake.gd $C/zz_lake.gd
pic() { PIC="$O/$1" timeout 1200 "$GODOT" --path clients/3d-spike --fixed-fps 60 --disable-vsync --resolution 1280x720 --script res://scripts/checks/zz_lake.gd 2>&1 | tee "$O/$1.log"; }
pic after
cp $K/furniture/furnishings.yaml keep.yaml
git show HEAD~2:$K/furniture/furnishings.yaml > $K/furniture/furnishings.yaml; pic before; cp keep.yaml $K/furniture/furnishings.yaml
python3 run32/flat.py || exit 1; git diff --stat; pic flat
"$GODOT" --headless --path clients/3d-spike --script res://scripts/checks/furniture_runs_check.gd 2>&1 | tee "$O/check.log" | grep -E "FAIL|PASS"
ls "$O"
