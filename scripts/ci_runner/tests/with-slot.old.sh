#!/bin/sh
# Run a heavy command (Blender, Godot) while holding one of N machine-wide slots.
# Usage: with-slot.sh <command> [args...]
# General jobs use slots 1-2; CAST_PRIORITY=1 jobs use slots 1-4 (3-4 reserved for them).
# While $ROOT/PRIORITY_ONLY exists, general jobs wait so the priority lane has the whole machine.
ROOT="$(cd "$(dirname "$0")" && pwd)"
FIRST=1
LAST=2
if [ "${CAST_PRIORITY:-0}" = 1 ]; then
  LAST=4
fi
while [ -e "$ROOT/PAUSE" ]; do
  echo "with-slot: heavy jobs are paused by the operator (remove $ROOT/PAUSE to resume); waiting" >&2
  sleep 60
done
while [ "${CAST_PRIORITY:-0}" != 1 ] && [ -e "$ROOT/PRIORITY_ONLY" ]; do
  echo "with-slot: the machine is reserved for the priority lane ($ROOT/PRIORITY_ONLY); waiting" >&2
  sleep 60
done
while :; do
  i=$FIRST
  while [ "$i" -le "$LAST" ]; do
    d="$ROOT/slot-$i"
    if mkdir "$d" 2>/dev/null; then
      echo $$ > "$d/pid"
      trap 'rm -rf "$d"' EXIT INT TERM
      "$@"
      exit $?
    fi
    pid="$(cat "$d/pid" 2>/dev/null)"
    if [ -n "$pid" ] && ! kill -0 "$pid" 2>/dev/null; then
      rm -rf "$d"
      continue
    fi
    i=$((i + 1))
  done
  sleep 10
done
