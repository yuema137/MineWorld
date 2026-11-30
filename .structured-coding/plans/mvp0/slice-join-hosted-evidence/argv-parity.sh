#!/usr/bin/env bash
# SJ C1 validation: the argument vector each launcher gives Godot, through argv-stub.sh (no Godot runs).
#   argv-parity.sh <repo> <old-launcher> [world]
# <old-launcher> is origin/main's mineworld-slice copied into <repo>'s root (its own folder decides where
# the client is). Prints, per case, PARITY or DIFF, then the new launcher's vectors for the SJ cases and the
# refusals with their exit codes. `world` adds the cases that host a world (they need target/debug/mineworld).
set -uo pipefail
repo="$1"
old="$2"
with_world="${3:-}"
here="$(cd "$(dirname "$0")" && pwd)"
export GODOT="$here/argv-stub.sh"
cd "$repo"

# ports, invites and perf session timestamps differ per run by construction
normalise() {
  sed -E -e 's/127\.0\.0\.1:[0-9]+/127.0.0.1:PORT/g' -e 's/--invite=[0-9a-f]{32}/--invite=INVITE/g' \
    -e 's/[0-9]{8}-[0-9]{6}/TIMESTAMP/g'
}

parity() {
  local old_args=() new_args=() mode=old
  for a in "$@"; do
    if [ "$a" = "::" ]; then mode=new; continue; fi
    if [ "$mode" = old ]; then old_args+=("$a"); else new_args+=("$a"); fi
  done
  [ ${#new_args[@]} -eq 0 ] && new_args=(${old_args[@]+"${old_args[@]}"})
  local a_out b_out
  a_out="$(bash "$old" ${old_args[@]+"${old_args[@]}"} 2>&1 | normalise; echo "exit ${PIPESTATUS[0]}")"
  b_out="$(bash ./mineworld-slice ${new_args[@]+"${new_args[@]}"} 2>&1 | normalise; echo "exit ${PIPESTATUS[0]}")"
  if [ "$a_out" = "$b_out" ]; then
    echo "PARITY  old [${old_args[*]-}] == new [${new_args[*]-}]"
  else
    echo "DIFF    old [${old_args[*]-}] vs new [${new_args[*]-}]"
    diff <(printf '%s\n' "$a_out") <(printf '%s\n' "$b_out")
  fi
}

show() {
  echo "--- new: ./mineworld-slice $*"
  bash ./mineworld-slice "$@" 2>&1 | normalise
  echo "exit ${PIPESTATUS[0]}"
}

echo "== = forms: byte-identical vectors to origin/main =="
parity
parity --server=127.0.0.1:7989 --invite=T --world-key=market-town --seat=visitor
parity --server=127.0.0.1:7989 --invite=T --world-key=market-town --seat=visitor --nickname=Ann
parity --server=127.0.0.1:7989 --invite=T --world-key=market-town --observe --observe-log=/x --watch=10
parity --perf
parity --world=lakeside --shots
parity --farfield
parity --market --frames
if [ "$with_world" = world ]; then
  parity --world
  parity --world --link
  parity --world=lakeside --seat :: --world=lakeside --sit-points
  parity --world=market-town --observe --observe-log=/x
  parity --world --street
fi

echo
echo "== SJ: the space forms =="
show --server 127.0.0.1:7989 --invite T --world-key=market-town --seat visitor
show --server 127.0.0.1:7989 --invite T --world-key=market-town --seat visitor --nickname Ann
show --server 127.0.0.1:7989 --invite T --world-key=market-town --join-check --join-wait=5

echo
echo "== SJ: refusals (exit 2, nothing started) =="
show --server 127.0.0.1:7989 --world-key=market-town
show --server=127.0.0.1:7989 --world-key=market-town
show --world-key=market-town --server 127.0.0.1:7989 --invite T --seat
show --world=lakeside --seat --link
show --server 127.0.0.1:7989 --invite
show --server --invite T
show --nickname
show --join-check
