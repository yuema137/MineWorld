#!/usr/bin/env bash
set -uo pipefail
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0
H=$PWD/.github/mt2
t() { echo "== test $*"; cargo test --locked --no-fail-fast "$@" 2>&1 | grep -E "^test .*FAILED|^test result|^error|panicked|left:|right:" -A5 | cut -c1-400 | head -200; echo "== ended ${PIPESTATUS[0]} $*"; }
g() { echo "== $1 $(date +%T)"; timeout 2400 godot --headless --path clients/3d-spike --script "res://scripts/checks/$1.gd" -- ${2:-} > /tmp/$1.txt 2>&1; echo "== $1 exit $? $(date +%T)"; grep -E "FAIL|PASS|SCRIPT|Parse|without a shadow|under a house" /tmp/$1.txt | cut -c1-400 | head -${3:-60}; }
p() { cp "$2" /tmp/keep; echo "== planted: $1"; python3 $H/plant.py "$2" "$3" "$4" || echo "== PLANT DID NOT FIT"; g ${5:-shell_ceiling_check} --world=${6:-social-cafe} 8; cp /tmp/keep "$2"; }
S=clients/3d-spike/scripts/places
case $1 in
rust) cargo fmt --all --check && echo "== fmt ok"; cargo clippy --locked -q -p mineworld-packages --all-targets -- -D warnings 2>&1 | tail -60; echo "== clippy packages ${PIPESTATUS[0]}"
  cargo clippy --locked -q -p mineworld-cli --test client_sit_checks -- -D warnings 2>&1 | tail -30; echo "== clippy checks ${PIPESTATUS[0]}"
  t -p mineworld-packages
  cargo run --locked -q -p mineworld-cli --bin mineworld -- packs validate presentation/mineworld-default/3D presentation/mineworld-greybox/3D 2>&1 | tail -8;;
ceiling) g shell_ceiling_check;;
doors) g shell_door_walls_check;;
camera) g camera_doorway_check;;
ground) g things_on_ground_check; g same_places_check; g undrawn_place_check; g leave_view_check;;
plants)
  p "a room's height is 3 m whatever the pack says" $S/shell_overhead.gd 'tall = float(style["ceiling"].get("height_m", tall))' 'tall = 3.0'
  p "at most eight lamps whatever the pack says" $S/shell_overhead.gd 'int(lamps.get("at_most", LEFT_OUT["at_most"]))' '8'
  p "the slab is always 0.1 m" $S/shell_overhead.gd 'return float(style["ceiling"].get("thick_m", LEFT_OUT["thick_m"]))' 'return 0.1'
  p "null under a later tag does not count" $S/shells.gd 'if bound.any(func(over: Dictionary) -> bool: return over.has(part) and over[part] == null):' 'if false:'
  p "the slab stops nothing" $S/shells.gd '_material("ceiling", style["ceiling"]), Build.LAYER_ART)' '_material("ceiling", style["ceiling"]), 0)'
  p "nothing is closed from below" $S/shell_doors.gd 'hole, open)' 'hole, false)'
  p "window lamps keep their range" $S/window_lamps.gd 'lamp.omni_range = ends_at' 'lamp.omni_range = own'
  p "a lamp may hang in a solid" $S/shell_overhead.gd 'if not blocks.any(in_one):' 'if true:'
  p "a cavity is closed too" $S/cut_mesh.gd 'for cavity in cavities:' 'for cavity in []:'
  p "lamps always burn" $S/shell_lamps.gd 'return room.has_point(eye) or' 'return true or'
  p "walls stop nothing" $S/shells.gd '_box(node, origin, lo, hi, bottom, top, mat, Build.LAYER_ART)' '_box(node, origin, lo, hi, bottom, top, mat, 0)';;
esac
