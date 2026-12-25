#!/bin/sh
# Longest conversations in a save, from the conversation pack's own conversation-ended facts (union of every
# seat's perceived stream, deduplicated by fact id). Usage: ended_max.sh MINEWORLD WORLD_DIR SAVE RUN_TXT [--packs DIR ...]
B=$1; W=$2; SAVE=$3; RUN=$4; shift 4
SEATS=$(sed -n 's/.*seats \([^;]*\);.*/\1/p' "$RUN" | head -1 | tr -d ',')
for s in $SEATS; do
  "$B" perceived "$W" --save "$SAVE" --person "$s" --json "$@" 2>/dev/null | grep '"event_type":"conversation-ended"'
done | awk '
{ id=$0; sub(/^\{"id":"/,"",id); sub(/".*/,"",id); if (seen[id]++) next
  f=$0; sub(/.*"first_line_at":/,"",f); sub(/,.*/,"",f)
  l=$0; sub(/.*"last_line_at":/,"",l); sub(/,.*/,"",l)
  n=$0; sub(/.*"lines":/,"",n); sub(/[,}].*/,"",n)
  d=l-f; c++; if (d>maxd) maxd=d; if (n+0>maxl) maxl=n+0; if (d>=600) n10++; if (d>=1800) n30++; if (d>=3180) n53++ }
END { printf "conversations %d\tlongest %.1f min\tmost lines %d\t>=10m %d\t>=30m %d\t>=53m %d\n", c, maxd/60, maxl, n10, n30, n53 }'
