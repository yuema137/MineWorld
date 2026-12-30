#!/usr/bin/env bash
set -uo pipefail
H=$PWD/.github/mt2; cd clients/3d-spike
if [ "$1" = pictures ]; then timeout 1500 godot --path . --script $H/pics.gd 2>&1 | grep -E "PIC|SCRIPT|Vulkan"; ls -la /tmp/pics; exit 0; fi
g() { local n=$1; shift; echo "== $n"; date +%T; timeout 1500 godot --headless --fixed-fps 60 --path . --script "res://scripts/checks/$1.gd" -- ${2:-} > "/tmp/$n.txt" 2>&1; echo "== $n exit $?"; date +%T; grep -E "FAIL|PASS|SCRIPT|SKIP|no files| seats, " "/tmp/$n.txt" | grep -v " seats, " | head -60; }
plant() { cp "$2" /tmp/keep; python3 -I $H/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT"; g "planted: $1" seated_space_check; cp /tmp/keep "$2"; }
C=scripts/slice/clip_contact.gd
if [ "$1" = all ]; then
  g record seated_space_check --record; grep -E "^(ROW|BARE|SEAT)" /tmp/record.txt
  sed "s#^open(.*#open('../../tools/cli/tests/fixtures/seated-space.json','w').write(out); print(len(rows))#" $H/fix.py > /tmp/fix.py; python3 -I /tmp/fix.py /tmp/record.txt
  g compare seated_space_check; plant "only where parts overlap" scripts/slice/drawn_inside.gd "const INSIDE := 0.5" "const INSIDE := 1.5"
fi
[ "$1" = stool ] && for c in drawn_inside_check stool_room_check seats_drawn_check seat_way_check; do g $c $c; done
if [ "$1" = one ]; then
  g compare seated_space_check
  plant "a seat without a pose is not told" $PWD/scripts/checks/seated_space_check.gd "_bare[seat_of] = true" "pass"
  C=scripts/slice/clip_contact.gd
  plant "nothing is inside" scripts/slice/drawn_inside.gd "const INSIDE := 0.5" "const INSIDE := 9.0"
  plant "a mesh that is a root is left out, walls not asked for" $C "if root is MeshInstance3D:" "if false:"
  git diff --stat
fi
exit 0
