set -u
O=$PWD/out; mkdir -p "$O"; C=clients/3d-spike/scripts/checks; F=clients/3d-spike/scripts/slice/furnishings.gd
cp run33/zz_shore.gd $C/zz_shore.gd
pic() { PIC="$O/$1" timeout 1500 "$GODOT" --path clients/3d-spike --fixed-fps 60 --disable-vsync --resolution 1280x720 --script res://scripts/checks/zz_shore.gd 2>&1 | tee "$O/$1.log"; }
pic after
cp $F keep.gd; git show HEAD~3:$F > $F; pic before; cp keep.gd $F
"$GODOT" --headless --path clients/3d-spike --script res://scripts/checks/things_on_ground_check.gd 2>&1 | tee "$O/check.log" | grep -E "FAIL|PASS"
ls "$O"
