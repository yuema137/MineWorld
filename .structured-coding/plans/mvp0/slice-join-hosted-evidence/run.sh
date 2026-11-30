#!/usr/bin/env bash
# Evidence run: host Market Town the way trial-luna/trial/start-server.sh does (minus --decisions, an LM
# file irrelevant to joining), then try to join it with the 3D client from origin/main.
#   run.sh <case>   case: space | equals | observe | observe-space | link
set -uo pipefail
repo=/Users/yuema137/mineworld-worktrees/slice-join-hosted
out=/Users/yuema137/mineworld-worktrees/_scratch/slice-join-hosted
case_name="$1"
port=7989
mkdir -p "$out/$case_name"
rm -rf "$out/$case_name/save"
invite="$(od -An -tx1 -N16 /dev/urandom | tr -d ' \n')"
cd "$repo"
MINEWORLD_INVITE="$invite" target/debug/mineworld server worlds/market-town --listen 127.0.0.1:$port \
  --solo --town --save "$out/$case_name/save" > "$out/$case_name/server.log" 2>&1 &
server_pid=$!
trap 'kill -INT $server_pid 2>/dev/null; sleep 2; kill $server_pid 2>/dev/null; wait $server_pid 2>/dev/null' EXIT
for _ in $(seq 1 150); do
  grep -q "listening on" "$out/$case_name/server.log" && break
  sleep 0.2
done
grep -m1 "listening on" "$out/$case_name/server.log" || { echo "server did not listen"; tail -20 "$out/$case_name/server.log"; exit 1; }
client="$out/$case_name/client.log"
# timeout <seconds> cmd…: run cmd in its own process group; kill the whole group after <seconds>
timeout() {
  local limit="$1"; shift
  set -m
  "$@" &
  local pid=$! t=0
  set +m
  while kill -0 "$pid" 2>/dev/null && [ "$t" -lt "$limit" ]; do sleep 1; t=$((t + 1)); done
  if kill -0 "$pid" 2>/dev/null; then
    echo "[run.sh] still running after ${limit}s; stopping the client" >&2
    kill -TERM -- "-$pid" 2>/dev/null; sleep 2; kill -KILL -- "-$pid" 2>/dev/null
    wait "$pid" 2>/dev/null; return 124
  fi
  wait "$pid"
}
case "$case_name" in
  space)
    # exactly the trial's 2D line, with the 3D launcher
    timeout 60 ./mineworld-slice --server 127.0.0.1:$port --invite "$invite" --world-key=market-town --seat visitor > "$client" 2>&1 ;;
  equals)
    timeout 60 ./mineworld-slice --server=127.0.0.1:$port --invite="$invite" --world-key=market-town --seat=visitor > "$client" 2>&1 ;;
  observe)
    timeout 120 ./mineworld-slice --server=127.0.0.1:$port --invite="$invite" --world-key=market-town --seat=visitor \
      --observe --observe-log="$out/$case_name/observe.log" --watch=10 > "$client" 2>&1 ;;
  link)
    timeout 180 ./mineworld-slice --server=127.0.0.1:$port --invite="$invite" --world-key=market-town --seat=visitor \
      --link > "$client" 2>&1 ;;
esac
echo "client exit: $?"
# never keep the token in evidence
grep -v "$invite" "$client" > "$client.clean"; mv "$client.clean" "$client"
grep -v "$invite" "$out/$case_name/server.log" > "$out/$case_name/server.clean"; mv "$out/$case_name/server.clean" "$out/$case_name/server.log"
