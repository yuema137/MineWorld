#!/bin/bash
# #609 bisect probe: run the 3D slice's landmark mode in checkout $1 under Xvfb + lavapipe, as
# `three_d_landmark_closes_the_west_view` does, and report whether Godot exits after its checks pass.
# On a hang (alive 180 s after "all landmark checks pass"), print every thread's native stack.
set -u
cand="$1"
log="$RUNNER_TEMP/slice.log"
cd "$cand" || exit 2
godot --always-on-top --resolution 1600x900 --path clients/3d-spike res://scenes/slice.tscn -- \
  --slice-landmark --gi=none --settings=none --aniso=off > "$log" 2>&1 &
pid=$!
start=$(date +%s)
passed_at=""
while kill -0 "$pid" 2>/dev/null; do
  now=$(date +%s)
  if [ -z "$passed_at" ] && grep -q "all landmark checks pass" "$log"; then passed_at=$now; fi
  if [ -n "$passed_at" ] && [ $((now - passed_at)) -ge 180 ]; then
    echo "::group::slice log"; cat "$log"; echo "::endgroup::"
    echo "::group::native stacks of $pid"
    sudo env DEBUGINFOD_URLS=https://debuginfod.ubuntu.com timeout 900 gdb -iex "set debuginfod enabled on" \
      -p "$pid" -batch -ex "set pagination off" -ex "info threads" -ex "thread apply all bt" 2>&1 \
      | grep -v -E '^(Download|Reading|warning: could not)' | head -900
    echo "::endgroup::"
    echo "::group::the pool's tasks, their functions named"
    grep '\[ff609\]' "$log"
    syms=()
    for a in $(grep -o 'sym 0x[0-9a-f]*' "$log" | awk '{print $2}' | sort -u); do
      [ "$a" = 0x0 ] || syms+=(-ex "info symbol $a")
    done
    if [ ${#syms[@]} -gt 0 ]; then
      sudo timeout 300 gdb -p "$pid" -batch "${syms[@]}" 2>&1 | grep -v -E '^(Download|Reading|\[New|warning)' | tail -40
    fi
    echo "::endgroup::"
    kill -9 "$pid"
    echo "RESULT HUNG: alive $((now - passed_at)) s after the checks passed ($((now - start)) s in all)"
    exit 1
  fi
  if [ $((now - start)) -ge 1500 ]; then
    cat "$log"; kill -9 "$pid"; echo "RESULT INCONCLUSIVE: no pass within 1500 s"; exit 3
  fi
  sleep 2
done
wait "$pid"; code=$?
tail -30 "$log"
echo "RESULT EXITED: code $code after $(( $(date +%s) - start )) s; checks passed: ${passed_at:+yes}"
