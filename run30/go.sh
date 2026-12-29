set -u
arm=$1; O=$PWD/out; mkdir -p "$O" bin; C=clients/3d-spike/scripts/checks
F=clients/3d-spike/scripts/places/shell_doors.gd
pic() {
  cp run30/zz_pic.gd $C/zz_pic.gd
  PIC="$O/$1" timeout 1500 "$GODOT" --path clients/3d-spike --fixed-fps 60 --disable-vsync --resolution 1280x720 --script res://scripts/checks/zz_pic.gd 2>&1 | tee "$O/pic-$1.log"
  rm -f $C/zz_pic.gd*
}
[ "$arm" = before ] && sed -i 's/^\t\t\t_clear_room(layout.*/\t\t\tpass/' $F
if [ "$arm" = ceiling ]; then python3 run30/ceiling.py || exit 1; fi
git diff --stat -- clients presentation
pic "$arm"
printf '#!/bin/bash\ncase " $* " in *" --import "*|*" --version "*) exec "%s" "$@";; esac\nexec "%s" --fixed-fps 30 --disable-vsync "$@"\n' "$GODOT" "$GODOT" > bin/godot; chmod 755 bin/godot
cp run30/film976.py run30/film976ci.py .; python3 film976ci.py || exit 1
export GODOT=$PWD/bin/godot PATH=$PWD/bin:$PATH FILM=$O
timeout 5000 bash mineworld-slice --world --shell-door --gi=none --res=1280x720 2>&1 | tee "$O/film.log"
ls "$O" | wc -l
grep -c "^FILM" "$O/film.log"
