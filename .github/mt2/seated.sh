#!/usr/bin/env bash
set -uo pipefail
H=$PWD/.github/mt2; cd clients/3d-spike
if [ "$1" = pictures ]; then timeout 1500 godot --path . --script $H/pics.gd 2>&1 | grep -E "PIC|SCRIPT|Vulkan"; ls -la /tmp/pics; exit 0; fi
g() { local n=$1; shift; echo "== $n"; date +%T; timeout 1500 godot --headless --fixed-fps 60 --path . --script "res://scripts/checks/$1.gd" -- ${2:-} > "/tmp/$n.txt" 2>&1; echo "== $n exit $?"; date +%T; grep -E "FAIL|PASS|SCRIPT|SKIP|no files| seats, " "/tmp/$n.txt" | grep -v " seats, " | head -60; }
plant() { cp "$2" /tmp/keep; python3 -I $H/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT"; g "planted: $1" seated_space_check; cp /tmp/keep "$2"; }
[ "$1" = all ] && { g compare seated_space_check; plant "one line up is enough" scripts/slice/clip_contact.gd "and not _above(solid, p + BESIDE).is_empty() else" "else"; }
[ "$1" = stool ] && for c in stool_room_check seats_drawn_check seat_way_check; do g $c $c; done
if [ "$1" = one ]; then
  g compare seated_space_check
  C=scripts/slice/clip_contact.gd
  plant "nothing is inside" $C '(first["normal"] as Vector3).y > 0.0 else {}' '(first["normal"] as Vector3).y > 2.0 else {}'
  plant "a mesh that is a root is left out, walls not asked for" $C "if root is MeshInstance3D:" "if false:"
  git diff --stat
fi
exit 0
