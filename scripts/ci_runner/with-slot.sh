#!/bin/sh
# Run a heavy command (Blender, Godot, a CI job) while holding one of N machine-wide slots.
# Usage: with-slot.sh <command> [args...]
# General jobs use slots 1-2; CAST_PRIORITY=1 jobs use slots 1-4 (3-4 reserved for them).
# While $ROOT/PAUSE exists every job waits; while $ROOT/PRIORITY_ONLY exists general jobs wait.
#
# LR1 (.structured-coding/plans/ci-local-runner/pr-lr1-self-hosted-runner.md §3, C-2): the slots are
# shared by two users, the operator's lanes and the CI runner's `mwci`, in /Users/Shared/mineworld-slots
# (root:mwslots 0770, with inherited ACL entries for both users by name).
#   - A holder is alive when `ps -p` finds it. `kill -0` on another user's live process fails with EPERM,
#     which the previous script read as dead.
#   - A failed reclaim moves on to the next slot; a full pass without a slot sleeps 10 s. It never spins.
#   - An unusable directory fails loudly (exit 2), never waits silently or runs the command unslotted.
# The command sees its slot as MINEWORLD_SLOT. Installed over the old copy by rename (slot-cutover),
# never edited in place: a running `sh` reads its script as it goes.
# The script runs on the system PATH, and its own tools are called by absolute path as well (B1 and N2 of the
# #806 review). The caller's PATH is restored only for the command it runs: it never decides which `ps` or
# `rm` judges a slot.
caller_path="$PATH"
PATH=/usr/bin:/bin:/usr/sbin:/sbin
export PATH
unset CDPATH ENV BASH_ENV
ROOT="${MINEWORLD_SLOTS:-/Users/Shared/mineworld-slots}"
SLEEP="${MINEWORLD_SLOT_SLEEP:-10}"
FIRST=1
LAST=2
if [ "${CAST_PRIORITY:-0}" = 1 ]; then
  LAST=4
fi

unusable() {
  echo "with-slot: cannot use $ROOT: $1" >&2
  exit 2
}

usable() {
  [ -d "$ROOT" ] || unusable "no such directory"
  why="$(/bin/ls "$ROOT" 2>&1 >/dev/null)" || unusable "${why:-cannot list it}"
}

usable
while [ -e "$ROOT/PAUSE" ]; do
  echo "with-slot: heavy jobs are paused by the operator (remove $ROOT/PAUSE to resume); waiting" >&2
  /bin/sleep 60
  usable
done
while [ "${CAST_PRIORITY:-0}" != 1 ] && [ -e "$ROOT/PRIORITY_ONLY" ]; do
  echo "with-slot: the machine is reserved for the priority lane ($ROOT/PRIORITY_ONLY); waiting" >&2
  /bin/sleep 60
  usable
done
while :; do
  i=$FIRST
  while [ "$i" -le "$LAST" ]; do
    d="$ROOT/slot-$i"
    if why="$(/bin/mkdir "$d" 2>&1)"; then
      echo $$ >"$d/pid"
      # Remove the slot on exit only while it is still ours: a slot freed by the CI's job-completed
      # hook may already be someone else's by the time a deferred trap runs.
      trap '[ "$(/bin/cat "$d/pid" 2>/dev/null)" = "$$" ] && /bin/rm -rf "$d"' EXIT
      trap 'exit 130' INT
      trap 'exit 143' TERM
      PATH="$caller_path"
      export PATH
      MINEWORLD_SLOT="$d" "$@"
      exit $?
    fi
    # "exists" is the only expected failure; anything else (EACCES, ENOENT) is loud.
    [ -d "$d" ] || [ -L "$d" ] || unusable "mkdir $d: $why"
    pid="$(/bin/cat "$d/pid" 2>/dev/null)"
    if [ -n "$pid" ] && ! /bin/ps -p "$pid" >/dev/null 2>&1; then
      # A stale slot: removed, it is retried at once. If it cannot be removed, it is left and the next
      # slot is tried: never a retry in place.
      if /bin/rm -rf "$d" 2>/dev/null && [ ! -e "$d" ]; then
        continue
      fi
    fi
    i=$((i + 1))
  done
  usable
  /bin/sleep "$SLEEP"
done
