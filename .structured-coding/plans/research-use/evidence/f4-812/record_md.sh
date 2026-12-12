#!/bin/sh
# Re-records the Milestone D cassette with the scripted stub (no model, US$0), as milestone_d_stub_server.py says.
set -u
cd /Users/yuema137/mineworld-worktrees/impl-812
OUT=/Users/yuema137/mineworld-worktrees/_evidence/f4-812/md-record
FIFO=$OUT/stdin.fifo
rm -f "$FIFO"; mkfifo "$FIFO"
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
