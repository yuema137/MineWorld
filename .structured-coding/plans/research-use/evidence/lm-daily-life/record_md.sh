#!/bin/sh
# Re-records the Milestone D cassette and its decision log with the scripted stub (no model, US$0), as
# milestone_d_stub_server.py says; #820's record_md.sh with the worktree and output as arguments.
# Usage: record_md.sh <worktree> <out-dir>   (then copy <out-dir>/milestone_d.* into the tests' cassettes/fixtures)
set -u
WT=$1
OUT=$2
mkdir -p "$OUT"
cd "$WT" || exit 2
FIFO=$OUT/stdin.fifo
rm -f "$FIFO" "$OUT/stub.out"; mkfifo "$FIFO"
(cd cognition/lm-controller/tests && uv run --locked python milestone_d_stub_server.py < "$FIFO" > "$OUT/stub.out" 2>&1) &
exec 9> "$FIFO"
while ! grep -q "port=" "$OUT/stub.out" 2>/dev/null; do sleep 1; done
PORT=$(sed -n 's/^port=//p' "$OUT/stub.out")
MINEWORLD_MILESTONE_D_BASE_URL=http://127.0.0.1:$PORT/v1 MINEWORLD_MILESTONE_D_MODEL=scripted-remembers \
  MINEWORLD_MILESTONE_D_RECORD=$OUT cargo test -p mineworld-cli --test milestone_d -- --ignored --exact \
  record_the_milestone_d_cassette > "$OUT/cargo.log" 2>&1
status=$?
exec 9>&-
echo "exit $status" >> "$OUT/cargo.log"
exit $status
