"""The last world instant a session's seats were consulted at, and the world days it covers from the 07:00 start.

Usage: reached_at.py SESSION_DIR
"""

import json
import sys
from pathlib import Path

BEGIN, DAY = 25_200, 86_400
last = 0
for path in Path(sys.argv[1], "cognition-state").glob("*.decisions.jsonl*"):
    for line in path.read_text(encoding="utf-8").splitlines():
        if '"kind":"decision"' in line:
            last = max(last, json.loads(line)["input"]["observation"]["at"])
elapsed = (last - BEGIN) / DAY
print(f"last consult at world second {last}: day {(last - BEGIN) // DAY}, "
      f"{(last % DAY) // 3600:02d}:{(last % 3600) // 60:02d}; {elapsed:.2f} world days from the start")
