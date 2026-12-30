#!/usr/bin/env bash
set -uo pipefail
H=$PWD/.github/mt2; cd clients/3d-spike
if [ "$1" = pictures ]; then timeout 1500 godot --path . --script $H/pics.gd 2>&1 | grep -E "PIC|SCRIPT|Vulkan"; ls -la /tmp/pics; exit 0; fi
g() { local n=$1; shift; echo "== $n"; date +%T; timeout 1500 godot --headless --fixed-fps 60 --path . --script "res://scripts/checks/$1.gd" -- ${2:-} > "/tmp/$n.txt" 2>&1; echo "== $n exit $?"; date +%T; grep -E "FAIL|PASS|SCRIPT|SKIP|no files| seats, " "/tmp/$n.txt" | head -14; }
plant() { cp "$2" /tmp/keep; python3 -I $H/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT"; g "planted: $1" seated_space_check; cp /tmp/keep "$2"; }
[ "$1" = all ] && g compare seated_space_check
[ "$1" = stool ] && for c in stool_room_check seats_drawn_check seat_way_check; do g $c $c; done
if [ "$1" = one ]; then
  g compare seated_space_check
  C=scripts/slice/clip_contact.gd
  plant "low undersides dropped" $C "if top - floor_y < LOWEST_SEAT and nrm.y <= 0.0:" "if top - floor_y < LOWEST_SEAT:"
  plant "hips exempt wherever they are" $C "and bn2 in SeatContact.SEAT_BONES and (seat_top - p.y) <= seat_m:" "and bn2 in SeatContact.SEAT_BONES or bn2 in SeatContact.SEAT_BONES:"
  plant "nothing is inside" $C '(first["normal"] as Vector3).y > 0.0 else {}' '(first["normal"] as Vector3).y > 2.0 else {}'
  plant "search stops a ring early" $C "if float(best[\"d\"]) <= (r - 1) * CELL_M:" "if float(best[\"d\"]) < INF:"
  plant "a mesh that is a root is left out, walls not asked for" $C "if root is MeshInstance3D:" "if false:"
  plant "the shells are not judged" scripts/checks/seated_space_check.gd "		if child.name == SliceFurnishings.NODE_NAME:" "		if child.name == SHELLS: continue\n		if child.name == SliceFurnishings.NODE_NAME:"
  git diff --stat
fi
exit 0
