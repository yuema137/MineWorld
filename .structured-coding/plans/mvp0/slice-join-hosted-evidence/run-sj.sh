#!/usr/bin/env bash
# SJ C1/C2 real runs: host a world the way trial-luna/trial/start-server.sh does (`mineworld server <world>
# --listen 127.0.0.1:<port> --solo --town --save <dir>` with MINEWORLD_INVITE set; without --decisions, an
# LM controller file irrelevant to joining), then join it with this branch's 3D launcher.
#   run-sj.sh <repo> <out> <case>
#   cases: window | market | cafe | lakeside | lakeside-visitor | bad-invite | closed-port | unknown-key | held
# Each client's output goes to <out>/<case>/client.log and its exit to the last line; the invite is removed
# from every kept log. Run Godot cases through cast-slots/with-slot.sh.
set -uo pipefail
repo="$1"
out="$2"
case_name="$3"
port=7991
dir="$out/$case_name"
rm -rf "$dir"
mkdir -p "$dir"
invite="$(od -An -tx1 -N16 /dev/urandom | tr -d ' \n')"
cd "$repo"

world=market-town
case "$case_name" in
  cafe) world=social-cafe ;;
  lakeside|lakeside-visitor) world=lakeside ;;
esac
packs=()
[ "$world" = lakeside ] && packs=(--packs "$repo/entities" --packs "$repo/presentation/mineworld-default")

server_pid=""
if [ "$case_name" != closed-port ]; then
  MINEWORLD_INVITE="$invite" target/debug/mineworld server "worlds/$world" --listen 127.0.0.1:$port \
    --solo --town --save "$dir/save" ${packs[@]+"${packs[@]}"} > "$dir/server.log" 2>&1 &
  server_pid=$!
  trap '[ -n "$server_pid" ] && { kill -INT $server_pid 2>/dev/null; sleep 2; kill $server_pid 2>/dev/null; wait $server_pid 2>/dev/null; }' EXIT
  for _ in $(seq 1 150); do
    grep -q "listening on" "$dir/server.log" && break
    sleep 0.2
  done
  grep -m1 "listening on" "$dir/server.log" || { echo "server did not listen"; tail -20 "$dir/server.log"; exit 1; }
fi

# limit <seconds> cmd…: run cmd in its own process group; kill the whole group after <seconds> (exit 124)
limit() {
  local secs="$1"; shift
  set -m
  "$@" &
  local pid=$! t=0
  set +m
  while kill -0 "$pid" 2>/dev/null && [ "$t" -lt "$secs" ]; do sleep 1; t=$((t + 1)); done
  if kill -0 "$pid" 2>/dev/null; then
    echo "[run-sj] still running after ${secs}s; stopping the client" >&2
    kill -TERM -- "-$pid" 2>/dev/null; sleep 2; kill -KILL -- "-$pid" 2>/dev/null
    wait "$pid" 2>/dev/null; return 124
  fi
  wait "$pid"
}

client="$dir/client.log"
join=(./mineworld-slice --server 127.0.0.1:$port --invite "$invite" --world-key=$world)
case "$case_name" in
  window)
    # the trial's 2D line, unchanged, given to the 3D launcher: windowed play, stopped after 60 s
    limit 60 "${join[@]}" --seat visitor > "$client" 2>&1 ;;
  market|cafe)
    limit 120 "${join[@]}" --join-check > "$client" 2>&1 ;;
  lakeside)
    # Lakeside has no `visitor` seat (the 3D default, Q-SJ-3): joined as its first seat, as --world does
    limit 120 "${join[@]}" --seat alba --join-check > "$client" 2>&1 ;;
  lakeside-visitor)
    limit 120 "${join[@]}" --join-check > "$client" 2>&1 ;;
  bad-invite)
    limit 120 ./mineworld-slice --server 127.0.0.1:$port --invite 00000000000000000000000000000000 \
      --world-key=$world --join-check > "$client" 2>&1 ;;
  closed-port)
    limit 120 ./mineworld-slice --server 127.0.0.1:$port --invite "$invite" --world-key=$world \
      --join-check --join-wait=5 > "$client" 2>&1 ;;
  unknown-key)
    # a world key no depiction or far field answers: refused by name before the join
    limit 120 ./mineworld-slice --server 127.0.0.1:$port --invite "$invite" --world-key=no-such-world \
      --join-check > "$client" 2>&1 ;;
  held)
    # a player holds `visitor` in the windowed client; a join check asks for the same seat meanwhile
    limit 90 "${join[@]}" --seat visitor > "$dir/holder.log" 2>&1 &
    holder=$!
    for _ in $(seq 1 60); do
      grep -q "seated as visitor" "$dir/holder.log" 2>/dev/null && break
      sleep 1
    done
    grep -m1 "seated as" "$dir/holder.log" || echo "[run-sj] the holder was not seated"
    limit 120 "${join[@]}" --seat visitor --join-check > "$client" 2>&1
    rc=$?
    wait "$holder" 2>/dev/null
    grep -v "$invite" "$dir/holder.log" > "$dir/holder.clean"; mv "$dir/holder.clean" "$dir/holder.log"
    (exit $rc) ;;
esac
rc=$?
echo "client exit: $rc" | tee -a "$client"
# the server's own record afterwards (no perturbation: what the connection submitted)
if [ -n "$server_pid" ]; then
  kill -INT "$server_pid" 2>/dev/null
  for _ in $(seq 1 50); do kill -0 "$server_pid" 2>/dev/null || break; sleep 0.2; done
  server_pid=""
  [ -d "$dir/save" ] && target/debug/mineworld inspect "$dir/save" > "$dir/inspect.txt" 2>&1
fi
# I-4: the launcher and the client never print the invite (counted before the logs are cleaned)
echo "invite lines in the client's output: $(grep -c "$invite" "$client")" | tee -a "$client.invite"
# never keep the token in evidence
for f in "$client" "$dir/server.log"; do
  [ -f "$f" ] && { grep -v "$invite" "$f" > "$f.clean"; mv "$f.clean" "$f"; }
done
rm -rf "$dir/save"
exit 0
