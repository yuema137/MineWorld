#!/usr/bin/env bash
set -uo pipefail
cd clients/3d-spike
g() { local n=$1; shift; echo "== $n"; date +%T; timeout 1500 godot --headless --fixed-fps 60 --path . --script "res://scripts/checks/$1.gd" -- ${2:-} > /tmp/$n.txt 2>&1; echo "== $n exit $?"; date +%T; grep -E "ROW|FAIL|PASS|SCRIPT|SKIP|ROOM| seats, " /tmp/$n.txt; }
g record seated_space_check --record
g stool stool_room_check
exit 0
